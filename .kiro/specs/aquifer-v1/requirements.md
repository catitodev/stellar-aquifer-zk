# AQUIFER v1 Requirements

## Functional Requirements

### FR1: ZK Water Quality Compliance
- System shall prove average turbidity <= threshold without revealing individual readings
- Input: 30 private readings, 1 public threshold
- Output: public compliance hash
- Constraint: avg >= 2 (sanity check)

### FR2: Autonomous Payment
- System shall pay producers automatically when compliance is proven
- Payment: USDC via x402 per-request
- Frequency: per reading or batched (MPP)
- Amount: configurable per agreement

### FR3: Producer Onboarding
- System shall require zero blockchain knowledge from producers
- No KYC required initially
- Auto-provisioned sponsored account
- WhatsApp notification on payment

### FR4: Privacy Preservation
- System shall not expose producer identity, location, or raw data
- ZK proofs for compliance
- Privacy pool for payments
- ASP membership without identification

## Non-Functional Requirements

### NFR1: Performance
- Proof generation: <5s on ESP32 WASM
- Payment settlement: <2s on Stellar
- Agent response: <1s

### NFR2: Security
- No hardcoded secrets
- All inputs validated
- Rate limiting on endpoints
- Encrypted communication

### NFR3: Cost
- Transaction fees: <US$ 0.00001
- Sensor cost: <US$ 150 per unit
- Off-ramp fee: <2%
