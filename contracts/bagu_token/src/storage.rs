use soroban_sdk::{Address, Env};

use crate::types::{AllowanceKey, AllowanceValue, DataKey, TokenConfig, TokenError};

// ── Config (instance) ─────────────────────────────────────────────────────────

/// Retorna `true` se o token já foi inicializado.
pub fn has_config(e: &Env) -> bool {
    e.storage().instance().has(&DataKey::Config)
}

/// Lê a configuração do token. Retorna `NotInitialized` se ausente.
pub fn get_config(e: &Env) -> Result<TokenConfig, TokenError> {
    e.storage()
        .instance()
        .get::<DataKey, TokenConfig>(&DataKey::Config)
        .ok_or(TokenError::NotInitialized)
}

/// Grava ou atualiza a configuração do token.
pub fn set_config(e: &Env, config: &TokenConfig) {
    e.storage().instance().set(&DataKey::Config, config);
}

// ── Balance (persistent) ──────────────────────────────────────────────────────

/// Retorna o saldo de `addr`; zero se nunca gravado.
pub fn get_balance(e: &Env, addr: &Address) -> i128 {
    e.storage()
        .persistent()
        .get::<DataKey, i128>(&DataKey::Balance(addr.clone()))
        .unwrap_or(0_i128)
}

/// Grava o novo saldo de `addr`.
pub fn set_balance(e: &Env, addr: &Address, amount: i128) {
    e.storage()
        .persistent()
        .set(&DataKey::Balance(addr.clone()), &amount);
}

// ── Allowance (temporary) ─────────────────────────────────────────────────────

/// Retorna a allowance atual de `from` → `spender`.
/// Trata expiração: se `expiration_ledger < ledger atual`, retorna zero.
pub fn get_allowance(e: &Env, from: &Address, spender: &Address) -> AllowanceValue {
    let key = DataKey::Allowance(AllowanceKey {
        from: from.clone(),
        spender: spender.clone(),
    });
    match e
        .storage()
        .temporary()
        .get::<DataKey, AllowanceValue>(&key)
    {
        Some(a) if a.expiration_ledger >= e.ledger().sequence() => a,
        _ => AllowanceValue {
            amount: 0,
            expiration_ledger: 0,
        },
    }
}

/// Grava uma allowance de `from` → `spender`.
///
/// - Se `amount > 0` e `expiration_ledger < ledger atual` → `AllowanceExpired`.
/// - Estende automaticamente o TTL da entrada temporary até `expiration_ledger`.
pub fn set_allowance(
    e: &Env,
    from: &Address,
    spender: &Address,
    amount: i128,
    expiration_ledger: u32,
) -> Result<(), TokenError> {
    if amount > 0 && expiration_ledger < e.ledger().sequence() {
        return Err(TokenError::AllowanceExpired);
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
    // Garante que a entrada sobreviva no ledger até expiration_ledger
    if amount > 0 {
        let live_for = expiration_ledger.saturating_sub(e.ledger().sequence());
        e.storage()
            .temporary()
            .extend_ttl(&key, live_for, live_for);
    }
    Ok(())
}

// ── Authorization (persistent) ────────────────────────────────────────────────

/// Retorna `true` se `addr` está autorizado a operar (padrão: `true`).
pub fn is_authorized(e: &Env, addr: &Address) -> bool {
    e.storage()
        .persistent()
        .get::<DataKey, bool>(&DataKey::Authorized(addr.clone()))
        .unwrap_or(true)
}

/// Grava o status de autorização de `addr`.
pub fn set_authorized_flag(e: &Env, addr: &Address, authorized: bool) {
    e.storage()
        .persistent()
        .set(&DataKey::Authorized(addr.clone()), &authorized);
}
