# Task: Soroban Verifier Contract

## Objective
Implement on-chain ZK proof verification using BN254 + Poseidon2 host functions.

## Files
- `crates/aquifer-soroban/src/lib.rs`
- `crates/aquifer-soroban/src/types.rs`
- `crates/aquifer-soroban/src/error.rs`
- `crates/aquifer-soroban/tests/verifier_test.rs`

## Requirements
- Verify UltraHonk proofs from Noir circuits
- Store ComplianceRecord per producer
- Emit events: compliance_verified, compliance_rejected
- require_auth on state-modifying functions
- Deploy on Stellar testnet

## Acceptance Criteria
- [ ] Contract compiles to WASM (`cargo build --target wasm32-unknown-unknown`)
- [ ] Verifies valid proofs → returns true, stores record
- [ ] Rejects invalid proofs → returns false, emits rejected event
- [ ] Integration tests pass with soroban-sdk/testutils

## Skills
- `/skill soroban-rust`
- `/skill stellar-zk`
