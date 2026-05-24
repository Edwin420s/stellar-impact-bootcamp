# School Management Contract Deployment Guide

This document provides a complete guide for deploying the School Management contract to Stellar testnet.

## Overview

The School Management contract implements a comprehensive student management system with the following features:
- `register_student` - Register a new student with name, wallet address, and class
- `get_student` - Retrieve student details by student ID
- `make_payment` - Process student payments to the school admin
- `update_student_class` - Update a student's class (requires student authentication)
- `get_student_payment_history` - Retrieve all payment records for a student
- `remove_student` - Remove a student and their payment history (requires student authentication)

## Prerequisites

- Linux system (Fedora 43 or similar)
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

Edit `contracts/school-management/Cargo.toml` to use Soroban SDK v23:

```toml
[workspace.dependencies]
soroban-sdk = "23"
```

## Building the Contract

Navigate to the contract directory and build:

```bash
cd live-sessions/week3-day1/schoool-management
cargo build --target wasm32v1-none --release
```

Or use the Makefile:

```bash
cd contracts/school-management
make build
```

The WASM file will be located at:
```
target/wasm32v1-none/release/school_management.wasm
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

Deploy the contract with constructor parameters (admin and token addresses):

```bash
soroban contract deploy \
  --wasm target/wasm32v1-none/release/school_management.wasm \
  --source my_identity \
  --network testnet \
  -- \
  --admin GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O \
  --token GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O
```

Example output:
```
✅ Deployed!
CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ
```

## Contract Interaction Examples

### Register a Student

```bash
soroban contract invoke \
  --id CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ \
  --source my_identity \
  --network testnet \
  -- \
  register_student \
  --student_wallet GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O \
  --name "John Doe" \
  --class_name College
```

### Get Student Details

```bash
soroban contract invoke \
  --id CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ \
  --network testnet \
  -- \
  get_student \
  --student_id 1
```

### Make Payment

```bash
soroban contract invoke \
  --id CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ \
  --source my_identity \
  --network testnet \
  -- \
  make_payment \
  --student_id 1 \
  --amount 1000000
```

### Update Student Class

```bash
soroban contract invoke \
  --id CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ \
  --source my_identity \
  --network testnet \
  -- \
  update_student_class \
  --student_id 1 \
  --new_class HighSchool
```

### Get Student Payment History

```bash
soroban contract invoke \
  --id CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ \
  --network testnet \
  -- \
  get_student_payment_history \
  --student_id 1
```

### Remove Student

```bash
soroban contract invoke \
  --id CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ \
  --source my_identity \
  --network testnet \
  -- \
  remove_student \
  --student_id 1
```

## Data Structures

### StudentDetails
```rust
pub struct StudentDetails {
    pub student_id: u64,
    pub name: String,
    pub wallet_address: Address,
    pub class_name: Class,
    pub total_paid: i128,
    pub is_registered: bool,
}
```

### Payment
```rust
pub struct Payment {
    pub student_id: u64,
    pub amount: i128,
    pub timestamp: u64,
}
```

### Class Enum
```rust
pub enum Class {
    Grade,
    HighSchool,
    College,
}
```

## Error Codes

- `InsufficientFunds = 1` - Payment amount is insufficient or zero
- `StudentNotFound = 2` - Student with given ID does not exist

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

**Solution:** Ensure you're using `wasm32v1-none` target and Soroban SDK v23+.

### Issue: Network connectivity issues with rustup

**Solution:** Try again later or use a different network connection. The wasm32v1-none target is smaller and downloads faster.

## Deployment Summary

- **Contract ID:** `CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ`
- **Network:** Stellar Testnet
- **Admin Address:** `GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O`
- **Token Address:** `GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O`
- **Explorer:** https://stellar.expert/explorer/testnet/tx/4044dcd8cdf4e14ab75928faa8bbf2e2cadfe85599d920305b20f2d8b60bfe8e
- **Lab:** https://lab.stellar.org/r/testnet/contract/CAAW6ZAMBCT3H4BL3MMU4UNDNG4PHG5ON362RUQRETKURFINJQVOCMZJ

## Test Results

All 6 tests passed successfully:
- test_register_student
- test_get_student
- test_make_payment
- test_update_student_class
- test_get_student_payment_history
- test_remove_student

## Key Files

- **Contract Source:** `contracts/school-management/src/school_management.rs`
- **Storage:** `contracts/school-management/src/storage.rs`
- **Errors:** `contracts/school-management/src/error.rs`
- **Events:** `contracts/school-management/src/events.rs`
- **Tests:** `contracts/school-management/src/test.rs`
- **WASM Output:** `target/wasm32v1-none/release/school_management.wasm`

## Additional Resources

- [Soroban Documentation](https://developers.stellar.org/docs/build/smart-contracts/overview)
- [Stellar Testnet Friendbot](https://friendbot.stellar.org/)
- [Soroban CLI Documentation](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli)

## Notes

- This deployment was tested on Linux
- Soroban CLI version 25.0.0 was used for stability
- The contract uses Soroban SDK v23.5.3
- WASM target `wasm32v1-none` is required for Rust 1.82+
- All contract functions implement proper authentication requirements
- Student removal also removes associated payment history
