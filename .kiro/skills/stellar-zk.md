---
name: stellar-zk
description: Zero-Knowledge proofs on Stellar using Noir and Soroban
---

# Stellar ZK Skill

## When to use
Implementing ZK circuits or verification in AQUIFER

## Noir Circuits
- Use assert for constraints
- Prefer Field over u32 for arithmetic
- Use hash for commitments (Poseidon2)
- Compile: nargo compile
- Test: nargo test

## Soroban Verification
- Host functions: bn254_g1_add, bn254_g1_mul, bn254_pairing_check, poseidon2
- Verify UltraHonk proofs
- Store results in contract state

## Flow
1. Noir circuit generates proof (client-side WASM)
2. bb.js compiles to WASM
3. Client generates proof locally
4. Soroban contract verifies via host functions
5. Contract triggers payment if valid

## References
- https://noir-lang.org/docs/
- https://docs.rs/soroban-sdk/latest/
- https://developers.stellar.org/docs/build/apps/zk
