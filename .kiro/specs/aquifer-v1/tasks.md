# AQUIFER v1 Tasks

## T1: ZK Circuit - Water Quality Compliance
- File: crates/aquifer-zk/circuits/aquifer_compliance.nr
- Input: 30 private readings, public threshold
- Output: public compliance hash
- Acceptance: compiles, tests pass, proof generates, verifies in Soroban

## T2: Soroban Verifier Contract
- File: crates/aquifer-soroban/contracts/verifier/src/lib.rs
- Verify UltraHonk proofs via BN254 host functions
- Store compliance results, emit events
- Acceptance: deploys to testnet, verifies valid, rejects invalid

## T3: x402 Facilitator
- File: crates/aquifer-x402/server/src/main.rs
- Accept x402 payment headers, verify via relayer
- Route to Soroban contract
- Acceptance: responds to paid, rejects unpaid with 402

## T4: VADO Agent
- File: crates/aquifer-agent/src/vado/main.rs
- Poll proofs, verify via Soroban, trigger RIVUS
- Acceptance: validates within 5s, triggers only if compliant

## T5: RIVUS Agent
- File: crates/aquifer-agent/src/rivus/main.rs
- Receive triggers, manage x402 MPP, route to pool
- Acceptance: processes within 2s, batching works

## T6: KARST Agent
- File: crates/aquifer-agent/src/karst/main.rs
- Statistical analysis, outlier detection (z-score > 3)
- Acceptance: detects tampering, flags events, escalates <1min

## T7: Frontend Dashboard
- File: crates/aquifer-app/frontend/src/
- Real-time charts, compliance status, payment history
- Acceptance: connects Freighter, mobile responsive, dark/light mode
