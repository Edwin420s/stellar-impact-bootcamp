# SEP-41 Token Contract Deployment Guide

This document provides a complete guide for deploying the SEP-41 token contract to Stellar testnet on Fedora 43.

## Overview

The SEP-41 token contract implements the Stellar token standard with the following features:
- `transfer` - Transfer tokens between addresses
- `transfer_from` - Transfer tokens on behalf of another address (with allowance)
- `burn` - Burn tokens from own account
- `burn_from` - Burn tokens on behalf of another address (with allowance)
- `mint` - Mint new tokens (used in initialization)
- `approve` - Approve spending allowance
- `balance` - Check token balance
- `allowance` - Check approved allowance

## Prerequisites

- Fedora 43
- Rust toolchain (1.84+ recommended)
- Cargo package manager
- Internet connection

## Installation Steps

### 1. Install System Dependencies

```bash
sudo dnf install dbus-devel pkgconf-pkg-config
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

### 4. Update Contract Dependencies

Edit `sep41-token/Cargo.toml` to use Soroban SDK v25:

```toml
[workspace.dependencies]
soroban-sdk = "25"
```

## Building the Contract

Navigate to the contract directory and build:

```bash
cd sep41-token
cargo build --target wasm32v1-none --release
```

The WASM file will be located at:
```
target/wasm32v1-none/release/sep41_token.wasm
```

## Deployment Steps

### 1. Configure Stellar Testnet Network

```bash
soroban network add testnet --rpc-url https://soroban-testnet.stellar.org:443 --network-passphrase "Test SDF Network ; September 2015"
```

### 2. Generate Identity

```bash
soroban keys generate my_identity
```

This saves the keypair in `~/.config/stellar/identity/my_identity.toml`

### 3. Get Public Key

```bash
soroban keys address my_identity
```

Example output: `GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O`

### 4. Fund Account with Friendbot

```bash
curl "https://friendbot.stellar.org/?addr=GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O"
```

### 5. Deploy Contract

```bash
soroban contract deploy --wasm target/wasm32v1-none/release/sep41_token.wasm --source my_identity --network testnet
```

Example output:
```
✅ Deployed!
CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL
```

### 6. Initialize Contract

Initialize the contract with an admin address and initial supply:

```bash
soroban contract invoke --id CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL --source my_identity --network testnet -- initialize --admin GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O --initial_supply 1000000
```

## Contract Interaction Examples

### Check Balance

```bash
soroban contract invoke --id CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL --network testnet -- balance --id GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O
```

### Transfer Tokens

```bash
soroban contract invoke --id CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL --source my_identity --network testnet -- transfer --from GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O --to <RECIPIENT_ADDRESS> --amount 100
```

### Approve Allowance

```bash
soroban contract invoke --id CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL --source my_identity --network testnet -- approve --from GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O --spender <SPENDER_ADDRESS> --amount 500 --live_until_ledger 100000
```

### Transfer From (using allowance)

```bash
soroban contract invoke --id CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL --source <SPENDER_ADDRESS> --network testnet -- transfer_from --spender <SPENDER_ADDRESS> --from GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O --to <RECIPIENT_ADDRESS> --amount 100
```

### Burn Tokens

```bash
soroban contract invoke --id CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL --source my_identity --network testnet -- burn --from GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O --amount 50
```

### Burn From

```bash
soroban contract invoke --id CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL --source <SPENDER_ADDRESS> --network testnet -- burn_from --spender <SPENDER_ADDRESS> --from GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O --amount 50
```

## Troubleshooting

### Issue: `soroban-cli v26.0.0` compilation fails with dependency conflicts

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

### Issue: Network connectivity issues with rustup

**Solution:** Try again later or use a different network connection. The wasm32v1-none target is smaller and downloads faster.

## Deployment Summary

- **Contract ID:** `CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL`
- **Network:** Stellar Testnet
- **Admin Address:** `GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O`
- **Initial Supply:** 1,000,000 tokens
- **Explorer:** https://stellar.expert/explorer/testnet/tx/3fc81cd5940b932acc619eeeb9665608402556d91024e9ef7b5245483eed482b
- **Lab:** https://lab.stellar.org/r/testnet/contract/CDKEH25LUQHRIDKLFVLI362NTRE5WAT3LGFQO3A6VUGPUT25VLHTY3BL

## Contract Information

- **Name**: SibToken
- **Symbol**: SIB
- **Decimals**: 18
- **Standard**: SEP-41

## Test Results

All 14 tests passed successfully:
- test_name
- test_symbol
- test_decimal
- test_mint
- test_transfer
- test_transfer_insufficient_funds
- test_approve
- test_transfer_from
- test_transfer_from_insufficient_allowance
- test_burn
- test_burn_insufficient_funds
- test_burn_from
- test_burn_from_insufficient_allowance
- test_balance_zero_for_new_address

## Key Files

- **Contract Source:** `sep41-token/contracts/sep41-token/src/our_token.rs`
- **Events:** `sep41-token/contracts/sep41-token/src/events.rs`
- **Storage:** `sep41-token/contracts/sep41-token/src/storage.rs`
- **Tests:** `sep41-token/contracts/sep41-token/src/test.rs`
- **WASM Output:** `sep41-token/target/wasm32v1-none/release/sep41_token.wasm`

## Additional Resources

- [Soroban Documentation](https://developers.stellar.org/docs/build/smart-contracts/overview)
- [SEP-41 Token Standard](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0046-005.md)
- [Stellar Testnet Friendbot](https://friendbot.stellar.org/)
- [Soroban CLI Documentation](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli)

## Notes

- This deployment was tested on Fedora 43
- Soroban CLI version 25.0.0 was used for stability
- The contract uses Soroban SDK v25.3.1
- WASM target `wasm32v1-none` is required for Rust 1.82+
- All contract functions implement SEP-41 standard requirements
