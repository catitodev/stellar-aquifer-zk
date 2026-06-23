# Task: VADO — Compliance Agent

## Objective
Implement autonomous agent that polls ZK proofs from edge devices and validates via Soroban.

## Files
- `crates/aquifer-agent/src/vado/main.rs`
- `crates/aquifer-agent/src/shared/` (config, error, stellar, channel, types)

## Requirements
- Poll edge endpoint every VADO_POLL_INTERVAL_SECS seconds
- Verify each proof via Soroban contract (< 5s latency)
- Trigger RIVUS payment on valid proof
- Forward readings to KARST for anomaly analysis
- Retry up to 3x with exponential backoff on network error
- Structured logs via `tracing` (no private data)

## Acceptance Criteria
- [ ] Loop runs continuously without memory leaks
- [ ] Valid proofs trigger payment within 5s
- [ ] Failed proofs logged with proof_hash (not raw data)
- [ ] Network failures retry correctly
- [ ] Unit tests with mock HTTP and mock Soroban

## Dependencies
- Task t02 (Soroban verifier contract)
- Shared module (Task 6 in main tasks.md)
