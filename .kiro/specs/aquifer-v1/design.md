# AQUIFER v1 Design

## Architecture

### Layer 1: Edge
- ESP32 sensors: turbidity, pH, temperature, dissolved oxygen
- WASM ZK prover: bb.js + noir_js
- Local proof generation without data exposure

### Layer 2: Agents
- VADO: validates ZK proofs via Soroban contract
- RIVUS: routes x402 payments via MPP sessions
- KARST: monitors patterns, detects anomalies

### Layer 3: Stellar Settlement
- Verifier Contract: BN254 + Poseidon2
- PES Registry: agreements, nullifiers, compliance tags
- Privacy Pool: shielded deposits/withdrawals
- ASP Merkle Trees: membership + exclusion

### Layer 4: Application
- React + Vite + Tailwind dashboard
- Freighter wallet integration
- WhatsApp bot notifications

## Data Flow
```
Sensor -> ZK Proof -> VADO -> Soroban Verify -> RIVUS -> x402 Payment -> Privacy Pool -> Producer Wallet -> PIX Off-ramp
```

## Key Decisions
- Stellar-only for MVP (no multi-chain)
- Phase 1: manual data collection (technician + kit)
- Phase 2: automated sensors (ESP32)
- Web2 -> Web2.5 -> Web3 adoption model
