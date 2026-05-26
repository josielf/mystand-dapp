use soroban_sdk::{contracterror, contracttype, Address, String};

// ── Tipos auxiliares ──────────────────────────────────────────────────────────

/// Chave composta para indexar allowances: (dono, spender)
#[derive(Clone)]
#[contracttype]
pub struct AllowanceKey {
    pub from: Address,
    pub spender: Address,
}

/// Valor de uma allowance armazenada
#[derive(Clone)]
#[contracttype]
pub struct AllowanceValue {
    pub amount: i128,
    pub expiration_ledger: u32,
}

/// Metadados e configuração do token (instance storage)
#[derive(Clone)]
#[contracttype]
pub struct TokenConfig {
    pub admin: Address,
    pub decimal: u32,
    pub name: String,
    pub symbol: String,
}

// ── DataKey ───────────────────────────────────────────────────────────────────

/// Chaves do storage do contrato.
///
/// Política de storage:
/// - `Config`       → instance    (vive enquanto o contrato existe)
/// - `Balance`      → persistent  (precisa de extend_ttl para contas ativas)
/// - `Allowance`    → temporary   (expira junto com expiration_ledger)
/// - `Authorized`   → persistent  (flags de congelamento de conta)
#[contracttype]
pub enum DataKey {
    Config,
    Balance(Address),
    Allowance(AllowanceKey),
    Authorized(Address),
}

// ── TokenError ────────────────────────────────────────────────────────────────

/// Erros tipados do contrato.
/// `#[contracterror]` serializa cada variante como u32 no XDR e permite
/// que chamadores distingam erros sem depender de strings de pânico.
#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum TokenError {
    /// `initialize()` já foi chamado anteriormente
    AlreadyInitialized    = 1,
    /// Contrato ainda não foi inicializado
    NotInitialized        = 2,
    /// Saldo insuficiente para a operação
    InsufficientBalance   = 3,
    /// Allowance insuficiente para a operação
    InsufficientAllowance = 4,
    /// Valor negativo passado onde apenas ≥ 0 é aceito
    NegativeAmount        = 5,
    /// `expiration_ledger` já passou ao tentar definir allowance
    AllowanceExpired      = 6,
    /// Conta não autorizada a realizar transferências
    Unauthorized          = 7,
}
