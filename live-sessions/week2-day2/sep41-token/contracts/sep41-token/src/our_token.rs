use soroban_sdk::{contract, contractimpl, Address, Env, IntoVal, MuxedAddress, String};

use crate::{
    error::ContractError,
    events::{Approval, Burn, Transfer},
    storage::{AllowanceKey, DataKey},
    token_trait::TokenInterface,
};

#[contract]
pub struct SibToken;

#[contractimpl]
impl SibToken {
    pub fn initialize(env: Env, admin: Address, initial_supply: i128) {
        Self::mint(env, admin, initial_supply);
    }
    pub fn balance(env: Env, id: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(id))
            .unwrap_or(0)
    }

    pub fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Allowance(AllowanceKey { from, spender }))
            .unwrap_or(0)
    }

    pub fn approve(
        env: Env,
        from: Address,
        spender: Address,
        amount: i128,
        live_until_ledger: u32,
    ) -> Result<(), ContractError> {
        from.require_auth();

        let from_balance = Self::balance(env.clone(), from.clone());

        if from_balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        let key = DataKey::Allowance(AllowanceKey {
            from: from.clone(),
            spender: spender.clone(),
        });

        env.storage().persistent().set(&key, &amount);

        Approval {
            from,
            spender,
            amount: amount.try_into().unwrap(),
            live_until_ledger: live_until_ledger.into_val(&env),
        }
        .publish(&env);

        Ok(())
    }

    pub fn transfer(
        env: &Env,
        from: Address,
        to: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        from.require_auth();
        let sender_balance = Self::balance(env.clone(), from.clone());

        let receiver_balance = Self::balance(env.clone(), to.clone());

        if sender_balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(sender_balance - amount));

        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &(receiver_balance + amount));

        Transfer {
            from,
            to,
            amount: amount.try_into().unwrap(),
        }
        .publish(env);

        Ok(())
    }

    pub fn decimals(_env: Env) -> u32 {
        18
    }

    pub fn name(env: Env) -> String {
        String::from_str(&env, "SibToken")
    }

    pub fn symbol(env: Env) -> String {
        String::from_str(&env, "SIB")
    }

    pub fn transfer_from(
        env: Env,
        spender: Address,
        from: Address,
        to: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        spender.require_auth();

        let allowance = Self::allowance(env.clone(), from.clone(), spender.clone());

        if allowance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        let sender_balance = Self::balance(env.clone(), from.clone());
        let receiver_balance = Self::balance(env.clone(), to.clone());

        if sender_balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        // Update allowance
        let new_allowance = allowance - amount;
        env.storage()
            .persistent()
            .set(
                &DataKey::Allowance(AllowanceKey {
                    from: from.clone(),
                    spender: spender.clone(),
                }),
                &new_allowance,
            );

        // Update balances
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(sender_balance - amount));

        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &(receiver_balance + amount));

        Transfer {
            from,
            to,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);

        Ok(())
    }

    pub fn burn(env: Env, from: Address, amount: i128) -> Result<(), ContractError> {
        from.require_auth();

        let balance = Self::balance(env.clone(), from.clone());

        if balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(balance - amount));

        Burn {
            from,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);

        Ok(())
    }

    pub fn burn_from(
        env: Env,
        spender: Address,
        from: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        spender.require_auth();

        let allowance = Self::allowance(env.clone(), from.clone(), spender.clone());

        if allowance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        let balance = Self::balance(env.clone(), from.clone());

        if balance < amount {
            return Err(ContractError::InsufficientFunds);
        }

        // Update allowance
        let new_allowance = allowance - amount;
        env.storage()
            .persistent()
            .set(
                &DataKey::Allowance(AllowanceKey {
                    from: from.clone(),
                    spender: spender.clone(),
                }),
                &new_allowance,
            );

        // Update balance
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(balance - amount));

        Burn {
            from,
            amount: amount.try_into().unwrap(),
        }
        .publish(&env);

        Ok(())
    }

    pub fn mint(env: Env, to: Address, amount: i128) {
        let balance = Self::balance(env.clone(), to.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to), &(balance + amount));
    }
}

impl TokenInterface for SibToken {
    fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        SibToken::allowance(env, from, spender)
    }

    fn approve(env: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
        SibToken::approve(env, from, spender, amount, live_until_ledger).unwrap();
    }

    fn balance(env: Env, id: Address) -> i128 {
        SibToken::balance(env, id)
    }

    fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
        let to_address = to.address();
        SibToken::transfer(&env, from, to_address, amount).unwrap();
    }

    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        SibToken::transfer_from(env, spender, from, to, amount).unwrap();
    }

    fn burn(env: Env, from: Address, amount: i128) {
        SibToken::burn(env, from, amount).unwrap();
    }

    fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        SibToken::burn_from(env, spender, from, amount).unwrap();
    }

    fn decimals(env: Env) -> u32 {
        SibToken::decimals(env)
    }

    fn name(env: Env) -> String {
        SibToken::name(env)
    }

    fn symbol(env: Env) -> String {
        SibToken::symbol(env)
    }
}
