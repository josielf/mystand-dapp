#![cfg(test)]

extern crate std;

use soroban_sdk::{testutils::Address as _, Address, Env, String};

use super::*;

// ── Helper ────────────────────────────────────────────────────────────────────

fn create_token(e: &Env) -> (BaguTokenClient, Address) {
    let admin = Address::generate(e);
    let id = e.register(BaguToken, ());
    let client = BaguTokenClient::new(e, &id);
    client.initialize(
        &admin,
        &7_u32,
        &String::from_str(e, "Bagu Token"),
        &String::from_str(e, "BAGU"),
    );
    (client, admin)
}

// ── Metadados ─────────────────────────────────────────────────────────────────

#[test]
fn test_initialize_metadata() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = create_token(&e);

    assert_eq!(client.decimals(), 7_u32);
    assert_eq!(client.name(), String::from_str(&e, "Bagu Token"));
    assert_eq!(client.symbol(), String::from_str(&e, "BAGU"));
    assert_eq!(client.admin(), admin);
}

#[test]
fn test_double_initialize_fails() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = create_token(&e);

    let result = client.try_initialize(
        &admin,
        &7_u32,
        &String::from_str(&e, "Other"),
        &String::from_str(&e, "OTH"),
    );
    assert!(result.is_err());
}

// ── Mint ──────────────────────────────────────────────────────────────────────

#[test]
fn test_mint_increases_balance() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let user = Address::generate(&e);

    client.mint(&user, &1_000_000_i128);
    assert_eq!(client.balance(&user), 1_000_000_i128);
}

#[test]
fn test_mint_negative_fails() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let user = Address::generate(&e);

    assert!(client.try_mint(&user, &-1_i128).is_err());
}

// ── Transfer ──────────────────────────────────────────────────────────────────

#[test]
fn test_transfer() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);

    client.mint(&alice, &500_i128);
    client.transfer(&alice, &bob, &200_i128);

    assert_eq!(client.balance(&alice), 300_i128);
    assert_eq!(client.balance(&bob), 200_i128);
}

#[test]
fn test_transfer_insufficient_balance_fails() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);

    client.mint(&alice, &100_i128);
    assert!(client.try_transfer(&alice, &bob, &200_i128).is_err());
}

// ── Burn ──────────────────────────────────────────────────────────────────────

#[test]
fn test_burn() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let user = Address::generate(&e);

    client.mint(&user, &1_000_i128);
    client.burn(&user, &400_i128);

    assert_eq!(client.balance(&user), 600_i128);
}

#[test]
fn test_burn_more_than_balance_fails() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let user = Address::generate(&e);

    client.mint(&user, &100_i128);
    assert!(client.try_burn(&user, &200_i128).is_err());
}

// ── Approve + transfer_from ───────────────────────────────────────────────────

#[test]
fn test_approve_and_transfer_from() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let owner = Address::generate(&e);
    let spender = Address::generate(&e);
    let recipient = Address::generate(&e);

    client.mint(&owner, &1_000_i128);
    client.approve(&owner, &spender, &300_i128, &100_u32);
    assert_eq!(client.allowance(&owner, &spender), 300_i128);

    client.transfer_from(&spender, &owner, &recipient, &150_i128);
    assert_eq!(client.balance(&owner), 850_i128);
    assert_eq!(client.balance(&recipient), 150_i128);
    assert_eq!(client.allowance(&owner, &spender), 150_i128);
}

#[test]
fn test_transfer_from_exceeds_allowance_fails() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let owner = Address::generate(&e);
    let spender = Address::generate(&e);
    let recipient = Address::generate(&e);

    client.mint(&owner, &1_000_i128);
    client.approve(&owner, &spender, &100_i128, &100_u32);
    assert!(client
        .try_transfer_from(&spender, &owner, &recipient, &200_i128)
        .is_err());
}

// ── Burn from ─────────────────────────────────────────────────────────────────

#[test]
fn test_burn_from() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let owner = Address::generate(&e);
    let spender = Address::generate(&e);

    client.mint(&owner, &1_000_i128);
    client.approve(&owner, &spender, &500_i128, &100_u32);
    client.burn_from(&spender, &owner, &200_i128);

    assert_eq!(client.balance(&owner), 800_i128);
    assert_eq!(client.allowance(&owner, &spender), 300_i128);
}

// ── Clawback ──────────────────────────────────────────────────────────────────

#[test]
fn test_clawback() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let user = Address::generate(&e);

    client.mint(&user, &1_000_i128);
    client.clawback(&user, &300_i128);

    assert_eq!(client.balance(&user), 700_i128);
}

// ── set_authorized ────────────────────────────────────────────────────────────

#[test]
fn test_frozen_account_cannot_transfer() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = create_token(&e);
    let alice = Address::generate(&e);
    let bob = Address::generate(&e);

    client.mint(&alice, &500_i128);
    assert!(client.authorized(&alice));

    client.set_authorized(&alice, &false);
    assert!(!client.authorized(&alice));

    assert!(client.try_transfer(&alice, &bob, &100_i128).is_err());
}

// ── set_admin ─────────────────────────────────────────────────────────────────

#[test]
fn test_set_admin() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _old_admin) = create_token(&e);
    let new_admin = Address::generate(&e);

    client.set_admin(&new_admin);
    assert_eq!(client.admin(), new_admin);
}
