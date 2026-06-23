---
inclusion: always
name: tech
description: AQUIFER technology stack and conventions
---

# AQUIFER Technology Stack

## Core Stack
- ZK Circuits: Noir + Barretenberg
- Smart Contracts: Soroban (Rust)
- Payments: x402 protocol (Stellar native)
- Agents: Rust (tokio async)
- Frontend: React + Vite + Tailwind
- IoT: ESP32 + WASM ZK prover

## Blockchain
- Stellar ONLY
- Protocol 25/26: BN254 + Poseidon2 host functions
- Native USDC
- x402 per-request + MPP session
- Fees: ~US$ 0.00001

## Code Conventions
- rustfmt default, max 100 chars
- snake_case functions/variables
- PascalCase types/structs
- SCREAMING_SNAKE_CASE constants
- kebab-case crate names
- Result<T,E> everywhere
- No unwrap() in production
- No panic! except in tests

## Documentation
- Doc comments (///) for public APIs only
- No inline comments explaining obvious code
- Reference external docs for complex logic
- NO AI-generated explanations in comments

## File Structure
- crates/aquifer-zk/ : Noir circuits + prover
- crates/aquifer-soroban/ : Soroban contracts
- crates/aquifer-x402/ : x402 server + client
- crates/aquifer-agent/ : VADO, RIVUS, KARST, EDGE
- crates/aquifer-zap/ : Liquidity pool integration
- crates/aquifer-edge/ : IoT firmware + bot
- crates/aquifer-app/ : React frontend

## Security Rules
- Use env vars for ALL secrets
- .env files are gitignored
- No hardcoded keys, seeds, or tokens
- Validate all inputs
- Access control via require_auth in contracts
