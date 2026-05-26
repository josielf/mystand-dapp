/// Lógica de negócio do token: mint, burn, transfer, approve.
///
/// Todas as funções são puras (sem require_auth) — a autorização é
/// responsabilidade do chamador em `lib.rs`.  Isso mantém a lógica
/// testável em isolamento e separa claramente "quem pode" de "o que faz".
use soroban_sdk::{contractevent, Address, Env};

use crate::{
    storage::{
        get_allowance, get_balance, is_authorized, set_allowance, set_authorized_flag, set_balance,
    },
    types::TokenError,
};

// ── Eventos SEP-41 ────────────────────────────────────────────────────────────
// O macro #[contractevent] gera a serialização XDR e o método .publish(&env).

#[contractevent]
pub struct MintEvent {
    pub admin: Address,
    pub to: Address,
    pub amount: i128,
}

#[contractevent]
pub struct BurnEvent {
    pub from: Address,
    pub amount: i128,
}

#[contractevent]
pub struct TransferEvent {
    pub from: Address,
    pub to: Address,
    pub amount: i128,
}

#[contractevent]
pub struct ApproveEvent {
    pub from: Address,
    pub spender: Address,
    pub amount: i128,
    pub expiration_ledger: u32,
}

#[contractevent]
pub struct ClawbackEvent {
    pub admin: Address,
    pub from: Address,
    pub amount: i128,
}

#[contractevent]
pub struct SetAuthorizedEvent {
    pub admin: Address,
    pub id: Address,
    pub authorize: bool,
}

// ── Mint ──────────────────────────────────────────────────────────────────────

/// Emite `amount` novos tokens em `to`.
pub fn mint(e: &Env, admin: &Address, to: &Address, amount: i128) -> Result<(), TokenError> {
    if amount < 0 {
        return Err(TokenError::NegativeAmount);
    }
    let balance = get_balance(e, to);
    set_balance(e, to, balance + amount);

    MintEvent {
        admin: admin.clone(),
        to: to.clone(),
        amount,
    }
    .publish(e);
    Ok(())
}

// ── Burn ──────────────────────────────────────────────────────────────────────

/// Destrói `amount` tokens de `from`.
pub fn burn(e: &Env, from: &Address, amount: i128) -> Result<(), TokenError> {
    if amount < 0 {
        return Err(TokenError::NegativeAmount);
    }
    let balance = get_balance(e, from);
    if balance < amount {
        return Err(TokenError::InsufficientBalance);
    }
    set_balance(e, from, balance - amount);

    BurnEvent {
        from: from.clone(),
        amount,
    }
    .publish(e);
    Ok(())
}

/// Destrói `amount` tokens de `from` consumindo a allowance de `spender`.
pub fn burn_from(
    e: &Env,
    spender: &Address,
    from: &Address,
    amount: i128,
) -> Result<(), TokenError> {
    if amount < 0 {
        return Err(TokenError::NegativeAmount);
    }
    let allowance = get_allowance(e, from, spender);
    if allowance.amount < amount {
        return Err(TokenError::InsufficientAllowance);
    }
    set_allowance(
        e,
        from,
        spender,
        allowance.amount - amount,
        allowance.expiration_ledger,
    )?;
    let balance = get_balance(e, from);
    if balance < amount {
        return Err(TokenError::InsufficientBalance);
    }
    set_balance(e, from, balance - amount);

    BurnEvent {
        from: from.clone(),
        amount,
    }
    .publish(e);
    Ok(())
}

// ── Transfer ──────────────────────────────────────────────────────────────────

/// Transfere `amount` tokens de `from` para `to`.
/// Valida autorização de `from` (set_authorized).
pub fn transfer(e: &Env, from: &Address, to: &Address, amount: i128) -> Result<(), TokenError> {
    if amount < 0 {
        return Err(TokenError::NegativeAmount);
    }
    if !is_authorized(e, from) {
        return Err(TokenError::Unauthorized);
    }
    let from_balance = get_balance(e, from);
    if from_balance < amount {
        return Err(TokenError::InsufficientBalance);
    }
    set_balance(e, from, from_balance - amount);
    set_balance(e, to, get_balance(e, to) + amount);

    TransferEvent {
        from: from.clone(),
        to: to.clone(),
        amount,
    }
    .publish(e);
    Ok(())
}

/// Consome allowance de `from` delegada a `spender` e transfere para `to`.
pub fn transfer_from(
    e: &Env,
    spender: &Address,
    from: &Address,
    to: &Address,
    amount: i128,
) -> Result<(), TokenError> {
    if amount < 0 {
        return Err(TokenError::NegativeAmount);
    }
    if !is_authorized(e, from) {
        return Err(TokenError::Unauthorized);
    }
    let allowance = get_allowance(e, from, spender);
    if allowance.amount < amount {
        return Err(TokenError::InsufficientAllowance);
    }
    set_allowance(
        e,
        from,
        spender,
        allowance.amount - amount,
        allowance.expiration_ledger,
    )?;
    let from_balance = get_balance(e, from);
    if from_balance < amount {
        return Err(TokenError::InsufficientBalance);
    }
    set_balance(e, from, from_balance - amount);
    set_balance(e, to, get_balance(e, to) + amount);

    TransferEvent {
        from: from.clone(),
        to: to.clone(),
        amount,
    }
    .publish(e);
    Ok(())
}

// ── Approve ───────────────────────────────────────────────────────────────────

/// Define a allowance de `from` → `spender` até `expiration_ledger`.
pub fn approve(
    e: &Env,
    from: &Address,
    spender: &Address,
    amount: i128,
    expiration_ledger: u32,
) -> Result<(), TokenError> {
    if amount < 0 {
        return Err(TokenError::NegativeAmount);
    }
    set_allowance(e, from, spender, amount, expiration_ledger)?;

    ApproveEvent {
        from: from.clone(),
        spender: spender.clone(),
        amount,
        expiration_ledger,
    }
    .publish(e);
    Ok(())
}

// ── Clawback (admin) ──────────────────────────────────────────────────────────

/// Admin retira `amount` tokens de `from` sem a autorização do dono.
pub fn clawback(
    e: &Env,
    admin: &Address,
    from: &Address,
    amount: i128,
) -> Result<(), TokenError> {
    if amount < 0 {
        return Err(TokenError::NegativeAmount);
    }
    let balance = get_balance(e, from);
    if balance < amount {
        return Err(TokenError::InsufficientBalance);
    }
    set_balance(e, from, balance - amount);

    ClawbackEvent {
        admin: admin.clone(),
        from: from.clone(),
        amount,
    }
    .publish(e);
    Ok(())
}

// ── Authorization (admin) ─────────────────────────────────────────────────────

/// Habilita ou congela a conta `id`.
pub fn set_authorized(e: &Env, admin: &Address, id: &Address, authorize: bool) {
    set_authorized_flag(e, id, authorize);
    SetAuthorizedEvent {
        admin: admin.clone(),
        id: id.clone(),
        authorize,
    }
    .publish(e);
}
