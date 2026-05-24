# School Management Contract - Day 2 Deployment Documentation

## Overview
This document contains all deployment information for the School Management Smart Contract deployed on Stellar Testnet as part of the Week 3 Day 2 assessment.

## Deployment Details

### Contract Information
- **Contract ID:** `CAIDGAKI2XDA7TIRT4YHBJHGVVZ5CGUQDSFF33LGZUDS2TWHVOVXT6IX`
- **Network:** Stellar Testnet
- **Deployment Date:** May 24, 2026
- **Admin Address:** `GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O`
- **Token Address:** `GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O`

### Transaction Information
- **Transaction Hash:** `e6355d83492c0af1bce1f2c119667b2bc62f7b4029f3b99dc5f3276c94be5c7b`
- **Explorer Link:** https://stellar.expert/explorer/testnet/tx/e6355d83492c0af1bce1f2c119667b2bc62f7b4029f3b99dc5f3276c94be5c7b
- **Lab Link:** https://lab.stellar.org/r/testnet/contract/CAIDGAKI2XDA7TIRT4YHBJHGVVZ5CGUQDSFF33LGZUDS2TWHVOVXT6IX

### WASM Information
- **WASM File:** `target/wasm32v1-none/release/school_management.wasm`
- **WASM Hash:** `2b8879321ab963a2650a4fba35e51f1d4afc5a02301cf55e6e46ae52f14e255d`
- **Build Target:** `wasm32v1-none`
- **Soroban SDK Version:** v23.5.3

## Implemented Functions

### 1. update_student_class
**Location:** `contracts/school-management/src/school_management.rs` (lines 126-149)

**Description:** Updates a student's class assignment.

**Parameters:**
- `student_id: u64` - The ID of the student to update
- `new_class: Class` - The new class to assign (Grade, HighSchool, or College)

**Authentication:** Requires student wallet authentication

**Returns:** `Result<(), ContractError>`

**Error Handling:**
- Returns `ContractError::StudentNotFound` if student doesn't exist

### 2. get_student_payment_history
**Location:** `contracts/school-management/src/school_management.rs` (lines 151-156)

**Description:** Retrieves all payment records for a specific student.

**Parameters:**
- `student_id: u64` - The ID of the student

**Authentication:** None (read-only function)

**Returns:** `Vec<Payment>` - Vector of payment records

**Payment Structure:**
```rust
pub struct Payment {
    pub student_id: u64,
    pub amount: i128,
    pub timestamp: u64,
}
```

### 3. remove_student
**Location:** `contracts/school-management/src/school_management.rs` (lines 158-179)

**Description:** Removes a student and their associated payment history from the system.

**Parameters:**
- `student_id: u64` - The ID of the student to remove

**Authentication:** Requires student wallet authentication

**Returns:** `Result<(), ContractError>`

**Error Handling:**
- Returns `ContractError::StudentNotFound` if student doesn't exist

**Side Effects:**
- Removes student record from persistent storage
- Removes all payment history associated with the student

## Additional Contract Functions

### register_student
- Registers a new student with name, wallet address, and class
- Returns the new student ID

### get_student
- Retrieves student details by student ID

### make_payment
- Processes student payments to the school admin
- Transfers tokens from student to admin
- Records payment in student's payment history

## Test Results

All 6 tests passed successfully:

| Test Name | Status | Description |
|-----------|--------|-------------|
| test_register_student | ✓ PASS | Verifies student registration works correctly |
| test_get_student | ✓ PASS | Verifies student retrieval by ID |
| test_make_payment | ✓ PASS | Verifies payment processing and token transfer |
| test_update_student_class | ✓ PASS | Verifies class update functionality |
| test_get_student_payment_history | ✓ PASS | Verifies payment history retrieval |
| test_remove_student | ✓ PASS | Verifies student removal and data cleanup |

**Test Command:** `cargo test`
**Test Environment:** Soroban SDK test environment with mocked authentication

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

### Class Enum
```rust
pub enum Class {
    Grade,
    HighSchool,
    College,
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

## Error Codes

| Error Code | Name | Description |
|------------|------|-------------|
| 1 | InsufficientFunds | Payment amount is insufficient or zero |
| 2 | StudentNotFound | Student with given ID does not exist |

## Storage Keys

```rust
pub enum DataKey {
    Admin,              // Contract administrator address
    Token,              // Token contract address
    Student(u64),       // Student details by ID
    StudentPayments(u64), // Payment history by student ID
    StudentCount,       // Total number of registered students
}
```

## Deployment Commands Used

### Build
```bash
cargo build --target wasm32v1-none --release
```

### Network Configuration
```bash
soroban network add testnet --rpc-url https://soroban-testnet.stellar.org:443 --network-passphrase "Test SDF Network ; September 2015"
```

### Contract Deployment
```bash
soroban contract deploy \
  --wasm target/wasm32v1-none/release/school_management.wasm \
  --source my_identity \
  --network testnet \
  -- \
  --admin GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O \
  --token GBIZZYEOBP7K7IUZVMXFVWL2POFSTFVN7UR2225355NS6X3KH5JAM23O
```

## Contract Interaction Examples

### Update Student Class
```bash
soroban contract invoke \
  --id CAIDGAKI2XDA7TIRT4YHBJHGVVZ5CGUQDSFF33LGZUDS2TWHVOVXT6IX \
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
  --id CAIDGAKI2XDA7TIRT4YHBJHGVVZ5CGUQDSFF33LGZUDS2TWHVOVXT6IX \
  --network testnet \
  -- \
  get_student_payment_history \
  --student_id 1
```

### Remove Student
```bash
soroban contract invoke \
  --id CAIDGAKI2XDA7TIRT4YHBJHGVVZ5CGUQDSFF33LGZUDS2TWHVOVXT6IX \
  --source my_identity \
  --network testnet \
  -- \
  remove_student \
  --student_id 1
```

## Project Structure

```
live-sessions/week3-day1/schoool-management/
├── contracts/
│   └── school-management/
│       ├── src/
│       │   ├── school_management.rs  # Main contract implementation
│       │   ├── storage.rs             # Data structures
│       │   ├── error.rs               # Error definitions
│       │   ├── events.rs              # Event definitions
│       │   ├── test.rs                # Test cases
│       │   └── lib.rs                 # Module declarations
│       ├── Cargo.toml                 # Dependencies
│       └── Makefile                   # Build commands
├── target/
│   └── wasm32v1-none/release/
│       └── school_management.wasm    # Compiled WASM
├── DEPLOYMENT.md                      # General deployment guide
├── DAY2_DEPLOYMENT.md                # This file
└── README.md                         # Project overview
```

## Technical Specifications

### Build Requirements
- Rust toolchain: 1.84+
- Soroban CLI: v25.0.0
- WASM target: wasm32v1-none
- Soroban SDK: v23.5.3

### System Requirements
- Linux system (Fedora 43 or similar)
- Cargo package manager
- Internet connection for testnet deployment

## Security Considerations

- All state-changing functions require proper authentication
- Student functions require student wallet authentication
- Admin functions require admin authentication
- Payment transfers use secure token contract interactions
- Student removal also removes associated payment history for data privacy

## Assessment Submission

### GitHub Repository
https://github.com/Edwin420s/stellar-impact-bootcamp

### Assessment Requirements Met
✓ Implement update_student_class function
✓ Implement get_student_payment_history function  
✓ Implement remove_student function
✓ Test all implemented functions
✓ Deploy contract to Stellar testnet

### Student Information
- **Name:** Edwin Mwiti
- **Email:** eduedwyn5@gmail.com
- **Assessment:** Week 3 Day 2 - Stellar Impact Bootcamp

## Notes

- This deployment uses the same identity for both admin and token for simplicity
- In production, these would be separate addresses
- The contract is deployed on Stellar Testnet for development and testing
- All functions implement proper error handling and authentication
- The contract follows Soroban best practices for smart contract development

## Additional Resources

- [Soroban Documentation](https://developers.stellar.org/docs/build/smart-contracts/overview)
- [Stellar Testnet Friendbot](https://friendbot.stellar.org/)
- [Soroban CLI Documentation](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli)
- [Stellar Expert Explorer](https://stellar.expert/)
- [Stellar Lab](https://lab.stellar.org/)

---

**Document Version:** 1.0  
**Last Updated:** May 24, 2026  
**Deployment Status:** ✅ Successfully Deployed
