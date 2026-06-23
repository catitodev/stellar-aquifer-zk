# AQUIFER Context

## Project
- Name: AQUIFER (Autonomous Quality Unit for Intelligence, Flow & Environmental Resilience)
- Focus: Privacy-preserving water quality PES on Stellar
- Stack: Noir, Soroban (Rust), x402, React/Vite/TypeScript
- Agents: VADO (compliance), RIVUS (payments), KARST (anomaly)
- License: CC BY-NC-SA 4.0

## Architecture
```
IoT Sensor → ZK Prover (WASM) → VADO → RIVUS (x402) → Stellar
                                   ↓
                           Soroban Verifier + Privacy Pool
                                   ↓
                               KARST (anomaly)
```

## Crates
- `aquifer-zk`: Noir ZK circuit + Rust types
- `aquifer-soroban`: Verifier + PES contracts
- `aquifer-zap`: PES Registry + Privacy Pool
- `aquifer-x402`: x402 facilitator server
- `aquifer-agent`: VADO, RIVUS, KARST, EDGE binaries
- `aquifer-edge`: IoT edge agent
- `aquifer-app`: React dashboard

## Key Constraints
- Zero friction for rural producers (no KYC, no wallet setup)
- ZK proofs are load-bearing (not decorative)
- Stellar-only for MVP (no multi-chain)
- No AI traces in code, no hardcoded secrets
- Result<T, E> everywhere, no unwrap() in production

## File Structure
- Spec: `.kiro/specs/aquifer-mvp/`
- Docs: `docs/` (ARCHITECTURE.md, REFERENCES.md)
- Config: `config/.env.example`

## References
- Noir: https://noir-lang.org/docs/
- Soroban: https://docs.rs/soroban-sdk/latest/
- x402: https://github.com/coinbase/x402
- Stellar ZK: https://developers.stellar.org/docs/build/apps/zk
