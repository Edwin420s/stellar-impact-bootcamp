# SEP-41 Token Contract

A Stellar SEP-41 compliant token contract implemented in Soroban SDK.

## Project Structure

```text
.
├── contracts
│   └── sep41-token
│       ├── src
│       │   ├── lib.rs
│       │   ├── our_token.rs
│       │   ├── token_trait.rs
│       │   ├── events.rs
│       │   ├── storage.rs
│       │   ├── error.rs
│       │   └── test.rs
│       └── Cargo.toml
├── Cargo.toml
└── README.md
```

## Contract Features

The SEP-41 token contract implements the Stellar token standard with the following functions:

- `initialize` - Initialize contract with admin and initial supply
- `transfer` - Transfer tokens between addresses
- `transfer_from` - Transfer tokens on behalf of another address (with allowance)
- `burn` - Burn tokens from own account
- `burn_from` - Burn tokens on behalf of another address (with allowance)
- `mint` - Mint new tokens (used in initialization)
- `approve` - Approve spending allowance
- `balance` - Check token balance
- `allowance` - Check approved allowance
- `name` - Get token name
- `symbol` - Get token symbol
- `decimals` - Get token decimals

## Contract Information

- **Name**: SibToken
- **Symbol**: SIB
- **Decimals**: 18
- **Standard**: SEP-41

## Building the Contract

```bash
cd contracts/sep41-token
cargo build --target wasm32v1-none --release
```

The WASM file will be located at:
```
target/wasm32v1-none/release/sep41_token.wasm
```

## Running Tests

```bash
cd contracts/sep41-token
cargo test
```

All 14 tests should pass successfully.

## Deployment

For deployment instructions, see the deployment guide in the parent directory:
```
../DEPLOYMENT.md
```

## Key Files

- **Contract Logic**: `contracts/sep41-token/src/our_token.rs`
- **SEP-41 Trait**: `contracts/sep41-token/src/token_trait.rs`
- **Events**: `contracts/sep41-token/src/events.rs`
- **Storage**: `contracts/sep41-token/src/storage.rs`
- **Error Handling**: `contracts/sep41-token/src/error.rs`
- **Tests**: `contracts/sep41-token/src/test.rs`
