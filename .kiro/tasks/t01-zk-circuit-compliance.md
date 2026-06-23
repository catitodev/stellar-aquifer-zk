# Task: ZK Circuit — Water Quality Compliance

## Objective
Implement `aquifer_compliance` Noir circuit proving average turbidity ≤ threshold without revealing individual readings.

## Files
- `crates/aquifer-zk/circuits/aquifer_compliance/src/main.nr`
- `crates/aquifer-zk/circuits/aquifer_compliance/Nargo.toml`
- `crates/aquifer-zk/src/lib.rs`
- `crates/aquifer-zk/src/prover.rs`
- `crates/aquifer-zk/tests/compliance_test.rs`

## Requirements
- Input: 30 readings (private), threshold (public), expected_hash (public)
- Output: bool (compliance valid)
- Constraints: avg <= threshold AND avg >= 2
- Hash: Poseidon2([avg, threshold])

## Acceptance Criteria
- [ ] Circuit compiles with `nargo compile`
- [ ] Unit tests pass with `nargo test`
- [ ] Rust types `ComplianceInput` and `ComplianceProof` compile
- [ ] Property-based tests validate invariants

## Skills
- `/skill noir-zk`
- `/skill stellar-zk`
