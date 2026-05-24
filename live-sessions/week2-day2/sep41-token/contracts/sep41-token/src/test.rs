#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, String};

use crate::our_token::{SibToken, SibTokenClient};

struct SetUpResult<'a> {
    env: Env,
    client: SibTokenClient<'a>,
    admin: Address,
    sender: Address,
    receiver: Address,
    spender: Address,
}

fn setup<'a>() -> SetUpResult<'a> {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(SibToken, ());

    let client = SibTokenClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let spender = Address::generate(&env);

    // Mint initial supply to admin (no auth needed for initialize)
    client.initialize(&admin, &1_000_000);

    SetUpResult {
        env,
        client,
        admin,
        sender,
        receiver,
        spender,
    }
}

#[test]
fn test_name() {
    let setup_result = setup();

    let name = setup_result.client.name();
    let token_name = String::from_str(&setup_result.env, "SibToken");
    assert_eq!(name, token_name);
}

#[test]
fn test_symbol() {
    let setup_result = setup();

    let name = setup_result.client.symbol();
    let token_name = String::from_str(&setup_result.env, "SIB");

    let not_token_name = String::from_str(&setup_result.env, "Sib");
    assert_eq!(name, token_name);
    assert_ne!(name, not_token_name);
}

#[test]
fn test_decimal() {
    let setup_result = setup();

    let decimal = setup_result.client.decimals();
    let token_decimal = 18;

    assert_eq!(decimal, token_decimal);
}

#[test]
fn test_mint() {
    let setup_result = setup();

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    assert_eq!(admin_balance, 1_000_000);
}

#[test]
fn test_transfer() {
    let setup_result = setup();

    // Transfer from admin to sender
    setup_result
        .client
        .transfer(&setup_result.admin, &setup_result.sender, &500);

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    let sender_balance = setup_result.client.balance(&setup_result.sender);

    assert_eq!(admin_balance, 999_500);
    assert_eq!(sender_balance, 500);
}

#[test]
fn test_transfer_insufficient_funds() {
    let setup_result = setup();

    // Try to transfer more than available
    let result = setup_result.client.try_transfer(
        &setup_result.sender,
        &setup_result.receiver,
        &1000,
    );

    assert!(result.is_err());
}

#[test]
fn test_approve() {
    let setup_result = setup();

    // Admin approves spender to spend 1000 tokens
    setup_result
        .client
        .approve(&setup_result.admin, &setup_result.spender, &1000, &100);

    let allowance = setup_result
        .client
        .allowance(&setup_result.admin, &setup_result.spender);

    assert_eq!(allowance, 1000);
}

#[test]
fn test_transfer_from() {
    let setup_result = setup();

    // Admin approves spender to spend 500 tokens
    setup_result
        .client
        .approve(&setup_result.admin, &setup_result.spender, &500, &100);

    // Spender transfers 300 from admin to receiver
    setup_result
        .client
        .transfer_from(&setup_result.spender, &setup_result.admin, &setup_result.receiver, &300);

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    let receiver_balance = setup_result.client.balance(&setup_result.receiver);
    let allowance = setup_result
        .client
        .allowance(&setup_result.admin, &setup_result.spender);

    assert_eq!(admin_balance, 999_700);
    assert_eq!(receiver_balance, 300);
    assert_eq!(allowance, 200);
}

#[test]
fn test_transfer_from_insufficient_allowance() {
    let setup_result = setup();

    // Admin approves spender to spend 100 tokens
    setup_result
        .client
        .approve(&setup_result.admin, &setup_result.spender, &100, &100);

    // Spender tries to transfer 200 from admin to receiver
    let result = setup_result.client.try_transfer_from(
        &setup_result.spender,
        &setup_result.admin,
        &setup_result.receiver,
        &200,
    );

    assert!(result.is_err());
}

#[test]
fn test_burn() {
    let setup_result = setup();

    // Admin burns 1000 tokens
    setup_result.client.burn(&setup_result.admin, &1000);

    let admin_balance = setup_result.client.balance(&setup_result.admin);

    assert_eq!(admin_balance, 999_000);
}

#[test]
fn test_burn_insufficient_funds() {
    let setup_result = setup();

    // Sender tries to burn tokens they don't have
    let result = setup_result.client.try_burn(&setup_result.sender, &1000);

    assert!(result.is_err());
}

#[test]
fn test_burn_from() {
    let setup_result = setup();

    // Admin approves spender to burn 500 tokens
    setup_result
        .client
        .approve(&setup_result.admin, &setup_result.spender, &500, &100);

    // Spender burns 300 tokens from admin
    setup_result
        .client
        .burn_from(&setup_result.spender, &setup_result.admin, &300);

    let admin_balance = setup_result.client.balance(&setup_result.admin);
    let allowance = setup_result
        .client
        .allowance(&setup_result.admin, &setup_result.spender);

    assert_eq!(admin_balance, 999_700);
    assert_eq!(allowance, 200);
}

#[test]
fn test_burn_from_insufficient_allowance() {
    let setup_result = setup();

    // Admin approves spender to burn 100 tokens
    setup_result
        .client
        .approve(&setup_result.admin, &setup_result.spender, &100, &100);

    // Spender tries to burn 200 tokens from admin
    let result = setup_result.client.try_burn_from(
        &setup_result.spender,
        &setup_result.admin,
        &200,
    );

    assert!(result.is_err());
}

#[test]
fn test_balance_zero_for_new_address() {
    let setup_result = setup();

    let balance = setup_result.client.balance(&setup_result.sender);
    assert_eq!(balance, 0);
}
