<p align="center">
  <img src="assets/logos/aquifer_icon.png" alt="AQUIFER" width="120" />
</p>

<h1 align="center">AQUIFER</h1>

<p align="center">
  <strong>Autonomous Quality Unit for Intelligence, Flow & Environmental Resilience</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Stellar-Protocol%2026-blue?logo=stellar" alt="Stellar" />
  <img src="https://img.shields.io/badge/ZK-Noir%20%2B%20Barretenberg-purple" alt="ZK Proofs" />
  <img src="https://img.shields.io/badge/Payments-x402%20%2B%20USDC-green" alt="x402" />
  <img src="https://img.shields.io/badge/Privacy-Confidential%20Token-orange" alt="Confidential Token" />
  <img src="https://img.shields.io/badge/License-CC%20BY--NC--SA%204.0-lightgrey" alt="License" />
</p>

<p align="center">
  Privacy-preserving, agentic infrastructure for water quality-based environmental payments on Stellar.
</p>

---

## The Problem

4 million rural producers in Brazil could receive payments for protecting water sources. 97% never heard of blockchain. The 3% who have, refuse because their income, location, and water quality data would be publicly exposed.

## The Solution

AQUIFER combines Zero-Knowledge proofs, autonomous agents, and x402 micropayments to deliver environmental payments with **zero friction**:

- **No KYC** — sponsored agent accounts
- **No wallet setup** — auto-provisioned
- **No blockchain knowledge** — WhatsApp notifications
- **No data exposure** — ZK proofs verify compliance without revealing sensitive data

---

## Three Autonomous Agents

<table align="center">
  <tr>
    <td align="center"><img src="assets/logos/vado_icon.png" width="64" /><br /><strong>VADO</strong></td>
    <td align="center"><img src="assets/logos/rivus_icon.png" width="64" /><br /><strong>RIVUS</strong></td>
    <td align="center"><img src="assets/logos/karst_icon.png" width="64" /><br /><strong>KARST</strong></td>
  </tr>
  <tr>
    <td align="center"><em>Compliance validation</em><br />Filters and verifies ZK proofs before payment</td>
    <td align="center"><em>Payment routing</em><br />Flows USDC micropayments via x402</td>
    <td align="center"><em>Anomaly detection</em><br />Reveals irregularities, flags fraud</td>
  </tr>
</table>

---

## Architecture

```
IoT Sensor → ZK Prover (WASM) → VADO (compliance) → RIVUS (x402 payment) → KARST (monitoring)
                                    ↓
                        Soroban Verifier + Confidential Token (OpenZeppelin)
                                    ↓
                        Private PES Payments (SEP-41 Confidential)
```

### Confidential Token Integration

AQUIFER integrates [OpenZeppelin's Confidential Token](https://github.com/OpenZeppelin/stellar-contracts) for:
- **Private balances** — Producer income is never exposed on-chain
- **Compliance hooks** — Environmental compliance verified before transfers
- **UltraHonk verification** — ZK proofs verified via Nethermind verifier
- **Auditor support** — Watershed managers can audit with view keys

---

## Dashboard Preview

<table>
  <tr>
    <td><img src="assets/buttons/view_dashboard_button.png" width="160" /></td>
    <td><img src="assets/buttons/connect_wallet_button.png" width="160" /></td>
    <td><img src="assets/buttons/zk_verified_button.png" width="160" /></td>
  </tr>
  <tr>
    <td><img src="assets/buttons/water_QA_score_button.png" width="160" /></td>
    <td><img src="assets/buttons/payment_receive_button.png" width="160" /></td>
    <td><img src="assets/buttons/anomaly_detected_button.png" width="160" /></td>
  </tr>
</table>

---

## Stack

| Layer | Technology |
|-------|------------|
| **ZK Circuits** | Noir + Barretenberg (UltraHonk) |
| **On-Chain** | Soroban (Rust), BN254 + Poseidon2, Confidential Token |
| **Payments** | x402 (per-request + MPP session), USDC, SEP-41 |
| **Agents** | Rust + tokio (VADO, RIVUS, KARST) |
| **IoT Edge** | ESP32 + WASM ZK prover |
| **Frontend** | React + Vite + TypeScript + TailwindCSS |
| **Wallet** | Freighter (Stellar native) |

---

## Project Structure

```
crates/
├── aquifer-zk/         # Noir ZK circuit + Rust types + property-based tests
├── aquifer-soroban/    # Soroban verifier + Confidential Token bridge
├── aquifer-zap/        # PES Registry + Privacy Pool
├── aquifer-x402/       # x402 facilitator server (axum)
├── aquifer-agent/      # Autonomous agents (VADO, RIVUS, KARST, EDGE)
├── aquifer-edge/       # IoT edge agent + simulated sensors
└── aquifer-app/        # React dashboard (Freighter + dark mode + responsive)
```

---

## Quick Start

```bash
# Run all Rust tests
cargo test --workspace

# Start frontend (requires npm install first)
cd crates/aquifer-app && npm install && npm run dev

# Run individual agents (requires .env.local with secrets)
cargo run --bin vado
cargo run --bin rivus
cargo run --bin karst

# Edge simulator
cargo run --bin edge
```

---

## UI Icons

<table>
  <tr>
    <td align="center"><img src="assets/icons/dashboard_icon.png" width="32" /><br /><sub>Dashboard</sub></td>
    <td align="center"><img src="assets/icons/wallet_icon.png" width="32" /><br /><sub>Wallet</sub></td>
    <td align="center"><img src="assets/icons/payment_icon.png" width="32" /><br /><sub>Payments</sub></td>
    <td align="center"><img src="assets/icons/sensor_icon.png" width="32" /><br /><sub>Sensors</sub></td>
    <td align="center"><img src="assets/icons/compliance_icon.png" width="32" /><br /><sub>Compliance</sub></td>
    <td align="center"><img src="assets/icons/map_icon.png" width="32" /><br /><sub>Map</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/notification_icon.png" width="32" /><br /><sub>Alerts</sub></td>
    <td align="center"><img src="assets/icons/sec_icon.png" width="32" /><br /><sub>Security</sub></td>
    <td align="center"><img src="assets/icons/send_icon.png" width="32" /><br /><sub>Send</sub></td>
    <td align="center"><img src="assets/icons/settings_icon.png" width="32" /><br /><sub>Settings</sub></td>
    <td align="center"><img src="assets/icons/profile_icon.png" width="32" /><br /><sub>Profile</sub></td>
    <td align="center"><img src="assets/icons/language_icon.png" width="32" /><br /><sub>Language</sub></td>
  </tr>
</table>

---

## Environment Setup

Copy the example env file and fill in your testnet values:

```bash
cp config/.env.example config/.env.local
```

See `config/.env.example` for all required variables. **Never commit `.env.local` or real secrets.**

---

## Security

- All secrets via environment variables — never hardcoded
- Pre-commit hook blocks secrets and sensitive patterns
- ZK proofs are load-bearing — privacy is enforced cryptographically
- Confidential Token ensures balances are never visible on-chain
- Audit trail available to watershed managers via auditor keys

---

## License

CC BY-NC-SA 4.0
