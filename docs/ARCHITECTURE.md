# AQUIFER Architecture

## Layer 1: Edge (IoT + ZK Proving)

- ESP32 sensors collect turbidity, pH, temperature, dissolved oxygen
- WASM ZK prover (bb.js + noir_js) runs locally on device
- Generates UltraHonk proof without exposing raw data

## Layer 2: Agents (Autonomous Intelligence)

### VADO — Compliance Agent
- Receives ZK proofs from edge devices
- Verifies proof validity via Soroban verifier contract
- Triggers payment request if compliance met

### RIVUS — Payment Router Agent
- Manages x402 per-request micropayments
- Batches high-frequency readings into MPP sessions
- Routes USDC to producer privacy pool

### KARST — Anomaly Detection Agent
- Monitors reading patterns for outliers
- Detects sensor tampering, environmental events
- Escalates to human review when needed

## Layer 3: Stellar Settlement

- **Verifier Contract**: BN254 + Poseidon2 verification
- **PES Registry**: Agreements, nullifiers, compliance tags
- **Privacy Pool**: Shielded deposits/withdrawals (SPP-inspired)
- **ASP Merkle Trees**: Certified producer membership + exclusion lists

## Layer 4: Application

- React + Vite + Tailwind dashboard
- Freighter wallet integration
- WhatsApp bot for zero-friction notifications
