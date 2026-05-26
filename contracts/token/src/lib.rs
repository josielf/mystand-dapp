#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, String,
};

// ── Tipos de armazenamento ────────────────────────────────────────────────────

/// Chave composta usada para indexar allowances: (dono, spender)
#[derive(Clone)]
#[contracttype]
pub struct AllowanceKey {
    pub from: Address,
    pub spender: Address,
}

/// Valor de uma allowance: quantidade aprovada + ledger de expiração
#[derive(Clone)]
#[contracttype]
pub struct AllowanceValue {
    pub amount: i128,
    pub expiration_ledger: u32,
}

/// Chaves do storage do contrato
#[contracttype]
pub enum DataKey {
    Admin,
    Decimals,
    Name,
    Symbol,
    Balance(Address),
    Allowance(AllowanceKey),
}

// ── Helpers de storage ────────────────────────────────────────────────────────

fn get_admin(e: &Env) -> Address {
    e.storage()
        .instance()
        .get(&DataKey::Admin)
        .expect("contrato não inicializado")
}

fn get_balance(e: &Env, addr: &Address) -> i128 {
    e.storage()
        .persistent()
        .get(&DataKey::Balance(addr.clone()))
        .unwrap_or(0)
}

fn put_balance(e: &Env, addr: &Address, amount: i128) {
    e.storage()
        .persistent()
        .set(&DataKey::Balance(addr.clone()), &amount);
}

fn get_allowance(e: &Env, from: &Address, spender: &Address) -> AllowanceValue {
    let key = DataKey::Allowance(AllowanceKey {
        from: from.clone(),
        spender: spender.clone(),
    });
    match e.storage().temporary().get::<_, AllowanceValue>(&key) {
        Some(a) if a.expiration_ledger >= e.ledger().sequence() => a,
        _ => AllowanceValue {
            amount: 0,
            expiration_ledger: 0,
        },
    }
}

fn write_allowance(
    e: &Env,
    from: &Address,
    spender: &Address,
    amount: i128,
    expiration_ledger: u32,
) {
    if amount > 0 && expiration_ledger < e.ledger().sequence() {
        panic!("expiration_ledger deve ser >= ledger atual");
    }
    let key = DataKey::Allowance(AllowanceKey {
        from: from.clone(),
        spender: spender.clone(),
    });
    e.storage().temporary().set(
        &key,
        &AllowanceValue {
            amount,
            expiration_ledger,
        },
    );
    // Em produção adicione extend_ttl para garantir que a entrada
    // sobreviva até expiration_ledger:
    // let live_for = expiration_ledger.saturating_sub(e.ledger().sequence());
    // e.storage().temporary().extend_ttl(&key, live_for, live_for);
}

// ── Contrato ──────────────────────────────────────────────────────────────────

#[contract]
pub struct Token;

#[contractimpl]
impl Token {
    // ── Inicialização ─────────────────────────────────────────────────────────

    /// Inicializa o token. Pode ser chamado apenas uma vez.
    pub fn initialize(e: Env, admin: Address, decimal: u32, name: String, symbol: String) {
        if e.storage().instance().has(&DataKey::Admin) {
            panic!("contrato já inicializado");
        }
        e.storage().instance().set(&DataKey::Admin, &admin);
        e.storage().instance().set(&DataKey::Decimals, &decimal);
        e.storage().instance().set(&DataKey::Name, &name);
        e.storage().instance().set(&DataKey::Symbol, &symbol);
    }

    // ── Funções de admin ──────────────────────────────────────────────────────

    /// Cria `amount` tokens e credita em `to`. Requer auth do admin.
    pub fn mint(e: Env, to: Address, amount: i128) {
        assert!(amount >= 0, "amount deve ser não-negativo");
        get_admin(&e).require_auth();

        let balance = get_balance(&e, &to);
        put_balance(&e, &to, balance + amount);

        e.events()
            .publish((symbol_short!("mint"),), (to, amount));
    }

    /// Transfere o papel de admin para `new_admin`. Requer auth do admin atual.
    pub fn set_admin(e: Env, new_admin: Address) {
        get_admin(&e).require_auth();
        e.storage().instance().set(&DataKey::Admin, &new_admin);
    }

    // ── Interface SEP-41 ──────────────────────────────────────────────────────

    /// Retorna quanto `spender` pode gastar em nome de `from`.
    pub fn allowance(e: Env, from: Address, spender: Address) -> i128 {
        get_allowance(&e, &from, &spender).amount
    }

    /// Autoriza `spender` a gastar até `amount` tokens de `from` até `expiration_ledger`.
    pub fn approve(
        e: Env,
        from: Address,
        spender: Address,
        amount: i128,
        expiration_ledger: u32,
    ) {
        assert!(amount >= 0, "amount deve ser não-negativo");
        from.require_auth();
        write_allowance(&e, &from, &spender, amount, expiration_ledger);
        e.events()
            .publish((symbol_short!("approve"),), (from, spender, amount, expiration_ledger));
    }

    /// Retorna o saldo de `id`.
    pub fn balance(e: Env, id: Address) -> i128 {
        get_balance(&e, &id)
    }

    /// Transfere `amount` tokens de `from` para `to`. Requer auth de `from`.
    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        assert!(amount >= 0, "amount deve ser não-negativo");
        from.require_auth();

        let from_balance = get_balance(&e, &from);
        assert!(from_balance >= amount, "saldo insuficiente");

        put_balance(&e, &from, from_balance - amount);
        put_balance(&e, &to, get_balance(&e, &to) + amount);

        e.events()
            .publish((symbol_short!("transfer"),), (from, to, amount));
    }

    /// Gasta allowance de `from` e transfere para `to`. Requer auth de `spender`.
    pub fn transfer_from(e: Env, spender: Address, from: Address, to: Address, amount: i128) {
        assert!(amount >= 0, "amount deve ser não-negativo");
        spender.require_auth();

        let allowance = get_allowance(&e, &from, &spender);
        assert!(allowance.amount >= amount, "allowance insuficiente");

        write_allowance(
            &e,
            &from,
            &spender,
            allowance.amount - amount,
            allowance.expiration_ledger,
        );

        let from_balance = get_balance(&e, &from);
        assert!(from_balance >= amount, "saldo insuficiente");

        put_balance(&e, &from, from_balance - amount);
        put_balance(&e, &to, get_balance(&e, &to) + amount);

        e.events()
            .publish((symbol_short!("xfr_from"),), (spender, from, to, amount));
    }

    /// Destrói `amount` tokens de `from`. Requer auth de `from`.
    pub fn burn(e: Env, from: Address, amount: i128) {
        assert!(amount >= 0, "amount deve ser não-negativo");
        from.require_auth();

        let from_balance = get_balance(&e, &from);
        assert!(from_balance >= amount, "saldo insuficiente");

        put_balance(&e, &from, from_balance - amount);

        e.events()
            .publish((symbol_short!("burn"),), (from, amount));
    }

    /// Destrói `amount` tokens de `from` usando a allowance de `spender`.
    pub fn burn_from(e: Env, spender: Address, from: Address, amount: i128) {
        assert!(amount >= 0, "amount deve ser não-negativo");
        spender.require_auth();

        let allowance = get_allowance(&e, &from, &spender);
        assert!(allowance.amount >= amount, "allowance insuficiente");

        write_allowance(
            &e,
            &from,
            &spender,
            allowance.amount - amount,
            allowance.expiration_ledger,
        );

        let from_balance = get_balance(&e, &from);
        assert!(from_balance >= amount, "saldo insuficiente");

        put_balance(&e, &from, from_balance - amount);

        e.events()
            .publish((symbol_short!("burn_from"),), (spender, from, amount));
    }

    // ── Metadados ─────────────────────────────────────────────────────────────

    pub fn decimals(e: Env) -> u32 {
        e.storage()
            .instance()
            .get(&DataKey::Decimals)
            .expect("não inicializado")
    }

    pub fn name(e: Env) -> String {
        e.storage()
            .instance()
            .get(&DataKey::Name)
            .expect("não inicializado")
    }

    pub fn symbol(e: Env) -> String {
        e.storage()
            .instance()
            .get(&DataKey::Symbol)
            .expect("não inicializado")
    }
}

#[cfg(test)]
mod test;
