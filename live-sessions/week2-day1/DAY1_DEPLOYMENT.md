# Basic Contract Deployment Guide

This document provides a complete guide for deploying the basic setter/getter contract to Stellar testnet.

## Overview

The basic contract implements a simple setter/getter pattern with temporary storage for string data on the Stellar blockchain. This contract demonstrates fundamental Soroban concepts including:
- `set_data` - Store a string value in temporary storage
- `get_data` - Retrieve the stored string value from temporary storage

## Prerequisites

- Linux system (Fedora/Ubuntu/Debian)
- Rust toolchain (1.84+ recommended)
- Cargo package manager
- Internet connection

## Installation Steps

### 1. Install System Dependencies

**Fedora:**
```bash
sudo dnf install dbus-devel pkgconf-pkg-config
```

**Ubuntu/Debian:**
```bash
sudo apt-get install build-essential pkg-config libssl-dev
```

### 2. Install Soroban CLI v25.0.0

```bash
cargo install soroban-cli --version 25.0.0
```

**Note:** Version 26.0.0 has compilation issues on some systems. Use 25.0.0 for stability.

### 3. Install WASM Target

For Rust 1.82+, use the `wasm32v1-none` target (required by Soroban SDK v25+):

```bash
rustup target add wasm32v1-none
```

**Important:** Do NOT use `wasm32-unknown-unknown` with Rust 1.82+ as it has incompatible features (reference-types, multi-value) that are not supported by Soroban Environment.

### 4. Verify Contract Dependencies

The contract uses Soroban SDK v23 as specified in `Cargo.toml`:

```toml
[workspace.dependencies]
soroban-sdk = "23"
```

## Building the Contract

Navigate to the contract directory and build:

```bash
cd live-sessions/week2-day1/basic-contract/contracts/basic-contract
make build
```

Or manually:

```bash
cargo build --target wasm32v1-none --release
```

The WASM file will be located at:
```
target/wasm32v1-none/release/basic_contract.wasm
```

**Build Output:**
- Wasm File: `basic_contract.wasm`
- Wasm Hash: `c141b917a7b03759de20f52127da247faf79ef80f95b269a7626e9d9d8d7e788`
- Wasm Size: 640 bytes
- Exported Functions: `get_data`, `set_data`

## Deployment Steps

### 1. Configure Stellar Testnet Network

```bash
stellar network add testnet --rpc-url https://soroban-testnet.stellar.org:443 --network-passphrase "Test SDF Network ; September 2015"
```

### 2. Generate Identity (if not already created)

```bash
stellar keys generate my_identity
```

This saves the keypair in `~/.config/stellar/identity/my_identity.toml`

### 3. List Available Identities

```bash
stellar keys ls
```

Example output: `my_identity`

### 4. Get Public Key

```bash
stellar keys address my_identity
```

Example output: `G...` (your public key)

### 5. Fund Account with Friendbot

Replace `<PUBLIC_KEY>` with your actual public key:

```bash
curl "https://friendbot.stellar.org/?addr=<PUBLIC_KEY>"
```

### 6. Deploy Contract

```bash
stellar contract deploy --wasm target/wasm32v1-none/release/basic_contract.wasm --source my_identity --network testnet
```

**Successful Deployment Output:**
```
ℹ️  Simulating install transaction…
ℹ️  Signing transaction: 02e31d951ba76710c8db2e6b1f7ca59eeb0f855522de773b457675d3e89188dc
🌎 Submitting install transaction…
ℹ️  Using wasm hash c141b917a7b03759de20f52127da247faf79ef80f95b269a7626e9d9d8d7e788
ℹ️  Simulating deploy transaction…
ℹ️  Transaction hash is e15aab127b5add5b77efa78b2a859b5ac852bb2b49f9433262134228d49da162
🔗 https://stellar.expert/explorer/testnet/tx/e15aab127b5add5b77efa78b2a859b5ac852bb2b49f9433262134228d49da162
ℹ️  Signing transaction: e15aab127b5add5b77efa78b2a859b5ac852bb2b49f9433262134228d49da162
🌎 Submitting deploy transaction…
🔗 https://lab.stellar.org/r/testnet/contract/CBYOROHCOK6WJ3XDD23YKBX3WQZXBXFDOTDIKO6CIL4DWF7YW3RLBXIS
✅ Deployed!
CBYOROHCOK6WJ3XDD23YKBX3WQZXBXFDOTDIKO6CIL4DWF7YW3RLBXIS
```

## Contract Interaction Examples

### Set Data

Store a string value in the contract:

```bash
stellar contract invoke --id CBYOROHCOK6WJ3XDD23YKBX3WQZXBXFDOTDIKO6CIL4DWF7YW3RLBXIS --source my_identity --network testnet -- set_data --name "Hello Stellar"
```

### Get Data

Retrieve the stored string value:

```bash
stellar contract invoke --id CBYOROHCOK6WJ3XDD23YKBX3WQZXBXFDOTDIKO6CIL4DWF7YW3RLBXIS --network testnet -- get_data
```

## Troubleshooting

### Issue: `stellar-cli v26.0.0` compilation fails with dependency conflicts

**Solution:** Use version 25.0.0 instead:
```bash
cargo install soroban-cli --version 25.0.0
```

### Issue: `wasm32-unknown-unknown` target not supported with Rust 1.82+

**Error:** `Rust compiler 1.82+ with target 'wasm32-unknown-unknown' is unsupported by the Soroban Environment`

**Solution:** Use `wasm32v1-none` target instead:
```bash
rustup target add wasm32v1-none
cargo build --target wasm32v1-none --release
```

### Issue: WASM validation error "reference-types not enabled"

**Solution:** Ensure you're using `wasm32v1-none` target and Soroban SDK v25+.

### Issue: Makefile build error with ls command

**Error:** `ls: cannot access 'target/wasm32v1-none/release/*.wasm': No such file or directory`

**Solution:** This is a Makefile path issue. The build actually succeeds. The WASM file is located at the workspace root: `target/wasm32v1-none/release/basic_contract.wasm`

### Issue: Identity not found error

**Error:** `Failed to find config identity for <identity>`

**Solution:** 
1. Check available identities with `stellar keys ls`
2. Use an existing identity name instead of email address
3. Or generate a new identity with `stellar keys generate <name>`

## Deployment Summary

- **Contract ID:** `CBYOROHCOK6WJ3XDD23YKBX3WQZXBXFDOTDIKO6CIL4DWF7YW3RLBXIS`
- **Network:** Stellar Testnet
- **Identity:** `my_identity`
- **Wasm Hash:** `c141b917a7b03759de20f52127da247faf79ef80f95b269a7626e9d9d8d7e788`
- **Wasm Size:** 640 bytes
- **Transaction Hash:** `e15aab127b5add5b77efa78b2a859b5ac852bb2b49f9433262134228d49da162`
- **Explorer:** https://stellar.expert/explorer/testnet/tx/e15aab127b5add5b77efa78b2a859b5ac852bb2b49f9433262134228d49da162
- **Lab:** https://lab.stellar.org/r/testnet/contract/CBYOROHCOK6WJ3XDD23YKBX3WQZXBXFDOTDIKO6CIL4DWF7YW3RLBXIS

## Contract Information

- **Name**: Basic Contract
- **Type**: Setter/Getter Pattern
- **Storage**: Temporary Storage
- **SDK Version**: Soroban SDK v23
- **Standard**: Custom (demonstration contract)

## Test Results

The contract includes unit tests that can be run with:

```bash
cargo test
```

**Test Functions:**
- `test` - Tests the `set_data` function
- `test_get_data` - Tests the `get_data` function

Both tests verify that the functions return `true` as expected.

## Key Files

- **Contract Source:** `contracts/basic-contract/src/lib.rs`
- **Implementation:** `contracts/basic-contract/src/setter_getter.rs`
- **Tests:** `contracts/basic-contract/src/test.rs`
- **Workspace Config:** `Cargo.toml`
- **Contract Config:** `contracts/basic-contract/Cargo.toml`
- **Build Script:** `contracts/basic-contract/Makefile`
- **WASM Output:** `target/wasm32v1-none/release/basic_contract.wasm`

## Contract Code Overview

### setter_getter.rs

```rust
use soroban_sdk::{contract, contractimpl, symbol_short, Env, String, Symbol};

#[contract]
pub struct SetterGetter;

const DATA: Symbol = symbol_short!("DATA");

#[contractimpl]
impl SetterGetter {
    pub fn set_data(env: Env, name: String) -> bool {
        env.storage().temporary().set(&DATA, &name);
        true
    }

    pub fn get_data(env: Env) -> bool {
        env.storage()
            .temporary()
            .get(&DATA)
            .unwrap_or(String::from_str(&env, "nil"));
        true
    }
}
```

**Note:** The `get_data` function currently returns `bool` instead of the actual string value. This is a demonstration contract and may need modification for production use.

## Additional Resources

- [Soroban Documentation](https://developers.stellar.org/docs/build/smart-contracts/overview)
- [Soroban CLI Documentation](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli)
- [Stellar Testnet Friendbot](https://friendbot.stellar.org/)
- [Storage Documentation](https://developers.stellar.org/docs/build/smart-contracts/storage/)

## Notes

- This deployment was tested on Linux
- Soroban CLI version 25.0.0 was used for stability
- The contract uses Soroban SDK v23
- WASM target `wasm32v1-none` is required for Rust 1.82+
- The contract uses temporary storage, which is cleared between contract invocations
- For persistent storage, use `env.storage().persistent()` instead
- The identity `my_identity` was used for deployment
