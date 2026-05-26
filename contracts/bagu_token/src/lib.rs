#![no_std]

mod storage;
mod token;
mod types;

use soroban_sdk::{contract, contractevent, contractimpl, Address, Env, String};

use storage::{get_allowance, get_balance, get_config, has_config, is_authorized, set_config};
use types::{TokenConfig, TokenError};

#[contractevent]
pub struct SetAdminEvent {
    pub old_admin: Address,
    pub new_admin: Address,
}

// ── Contrato ──────────────────────────────────────────────────────────────────

#[contract]
pub struct BaguToken;

#[contractimpl]
impl BaguToken {
    // ── Inicialização ─────────────────────────────────────────────────────────

    /// Inicializa o token. Pode ser chamado apenas uma vez.
    ///
    /// `admin` deve assinar a transação (require_auth) para provar posse.
    pub fn initialize(
        e: Env,
        admin: Address,
        decimal: u32,
        name: String,
        symbol: String,
    ) -> Result<(), TokenError> {
        if has_config(&e) {
            return Err(TokenError::AlreadyInitialized);
        }
        admin.require_auth();
        set_config(
            &e,
            &TokenConfig {
                admin,
                decimal,
                name,
                symbol,
            },
        );
        Ok(())
    }

    // ── Funções de admin ──────────────────────────────────────────────────────

    /// Retorna o endereço do admin atual.
    pub fn admin(e: Env) -> Result<Address, TokenError> {
        Ok(get_config(&e)?.admin)
    }

    /// Transfere o papel de admin para `new_admin`. Requer auth do admin atual.
    pub fn set_admin(e: Env, new_admin: Address) -> Result<(), TokenError> {
        let mut config = get_config(&e)?;
        config.admin.require_auth();
        let old_admin = config.admin.clone();
        config.admin = new_admin.clone();
        set_config(&e, &config);
        SetAdminEvent { old_admin, new_admin }.publish(&e);
        Ok(())
    }

    /// Emite `amount` tokens em `to`. Requer auth do admin.
    pub fn mint(e: Env, to: Address, amount: i128) -> Result<(), TokenError> {
        let config = get_config(&e)?;
        config.admin.require_auth();
        token::mint(&e, &config.admin, &to, amount)
    }

    /// Retira `amount` tokens de `from` sem a aprovação do dono (admin only).
    pub fn clawback(e: Env, from: Address, amount: i128) -> Result<(), TokenError> {
        let config = get_config(&e)?;
        config.admin.require_auth();
        token::clawback(&e, &config.admin, &from, amount)
    }

    /// Congela (`false`) ou descongela (`true`) a conta `id`. Requer auth do admin.
    pub fn set_authorized(e: Env, id: Address, authorize: bool) -> Result<(), TokenError> {
        let config = get_config(&e)?;
        config.admin.require_auth();
        token::set_authorized(&e, &config.admin, &id, authorize);
        Ok(())
    }

    // ── Interface SEP-41 ──────────────────────────────────────────────────────

    /// Retorna quanto `spender` pode gastar em nome de `from`.
    pub fn allowance(e: Env, from: Address, spender: Address) -> Result<i128, TokenError> {
        get_config(&e)?;
        Ok(get_allowance(&e, &from, &spender).amount)
    }

    /// Autoriza `spender` a gastar até `amount` tokens de `from`
    /// até o ledger `expiration_ledger`. Requer auth de `from`.
    pub fn approve(
        e: Env,
        from: Address,
        spender: Address,
        amount: i128,
        expiration_ledger: u32,
    ) -> Result<(), TokenError> {
        get_config(&e)?;
        from.require_auth();
        token::approve(&e, &from, &spender, amount, expiration_ledger)
    }

    /// Retorna o saldo de `id`.
    pub fn balance(e: Env, id: Address) -> Result<i128, TokenError> {
        get_config(&e)?;
        Ok(get_balance(&e, &id))
    }

    /// Saldo disponível para gasto.
    /// Em tokens sem congelamento parcial é igual ao saldo total.
    pub fn spendable_balance(e: Env, id: Address) -> Result<i128, TokenError> {
        get_config(&e)?;
        Ok(get_balance(&e, &id))
    }

    /// Retorna se `id` está autorizado a realizar transferências.
    pub fn authorized(e: Env, id: Address) -> Result<bool, TokenError> {
        get_config(&e)?;
        Ok(is_authorized(&e, &id))
    }

    /// Transfere `amount` tokens de `from` para `to`. Requer auth de `from`.
    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) -> Result<(), TokenError> {
        get_config(&e)?;
        from.require_auth();
        token::transfer(&e, &from, &to, amount)
    }

    /// Gasta a allowance de `from` delegada a `spender` e transfere para `to`.
    /// Requer auth de `spender`.
    pub fn transfer_from(
        e: Env,
        spender: Address,
        from: Address,
        to: Address,
        amount: i128,
    ) -> Result<(), TokenError> {
        get_config(&e)?;
        spender.require_auth();
        token::transfer_from(&e, &spender, &from, &to, amount)
    }

    /// Destrói `amount` tokens de `from`. Requer auth de `from`.
    pub fn burn(e: Env, from: Address, amount: i128) -> Result<(), TokenError> {
        get_config(&e)?;
        from.require_auth();
        token::burn(&e, &from, amount)
    }

    /// Destrói `amount` tokens de `from` usando a allowance de `spender`.
    /// Requer auth de `spender`.
    pub fn burn_from(
        e: Env,
        spender: Address,
        from: Address,
        amount: i128,
    ) -> Result<(), TokenError> {
        get_config(&e)?;
        spender.require_auth();
        token::burn_from(&e, &spender, &from, amount)
    }

    // ── Metadados SEP-41 ──────────────────────────────────────────────────────

    pub fn decimals(e: Env) -> Result<u32, TokenError> {
        Ok(get_config(&e)?.decimal)
    }

    pub fn name(e: Env) -> Result<String, TokenError> {
        Ok(get_config(&e)?.name)
    }

    pub fn symbol(e: Env) -> Result<String, TokenError> {
        Ok(get_config(&e)?.symbol)
    }
}

#[cfg(test)]
mod test;
