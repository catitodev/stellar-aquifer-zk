# AQUIFER — BUIDL Texto Completo (DoraHacks)

---

## ABA 1: PERFIL

### Logotipo
[Uploadar logo AQUIFER — 480×480px, PNG/JPEG < 2MB]

### Visão (Vision)

AQUIFER is a privacy-preserving, agentic infrastructure for water quality-based environmental payments on Stellar. Small rural producers in Brazil's Southeast receive automated USDC micropayments via x402 when IoT sensors prove water compliance — without exposing sensitive data, location, or identity. Zero-Knowledge proofs verified on Stellar Soroban ensure environmental integrity while preserving producer privacy. Three autonomous agents (VADO, RIVUS, KARST) operate 24/7 with zero friction: no KYC, no wallet setup, no blockchain knowledge required.

### Categoria
Criptografia / Web3

### Este BUIDL é um agente de IA?
Sim

### GitHub/GitLab/Bitbucket
https://github.com/catitodev/aquifer-zk

### Site do projeto (opcional)
[Deixar em branco por enquanto]

### Vídeo de demonstração
[Deixar em branco — preencher no dia 28-29 de junho]

### Ligações sociais (pelo menos uma)
https://x.com/catitodev
https://www.linkedin.com/in/catitodev

---

## ABA 2: DETALHES

### Descrição Detalhada (Detailed Description)

AQUIFER (Autonomous Quality Unit for Intelligence, Flow & Environmental Resilience) is the first privacy-preserving, agentic infrastructure for water quality-based Payment for Ecosystem Services (PES) built on Stellar.

THE PROBLEM

Brazil's Southeast region holds ~200,000 small rural producers who could receive payments for protecting water sources. Yet 97% never heard of blockchain, and the 3% who have refuse because their income, location, and water quality data would be publicly exposed on transparent ledgers. Current PES programs suffer from:

- High transaction costs: NGOs, banks, and auditors consume 30-50% of PES value
- Lack of transparency: Difficult to track if payments reach producers
- Data exposure: Producers must expose revenue, location, and environmental data
- Bureaucracy: Complex KYC, physical signatures, bank accounts required
- Payment delays: Quarterly or annual cycles, not weekly
- No continuous monitoring: Spot inspections, not real-time

THE SOLUTION

AQUIFER combines three technologies never before integrated for environmental payments:

1. ZERO-KNOWLEDGE PROOFS (Noir + Barretenberg)
   - IoT sensors generate ZK proofs locally (WASM on device)
   - Prove water turbidity ≤ 10 NTU without revealing individual readings
   - Prove producer is certified without exposing identity
   - Prove payment integrity without exposing sender/receiver

2. AUTONOMOUS AGENTS (Rust + tokio)
   - VADO: Compliance agent — validates ZK proofs before authorizing payment
   - RIVUS: Payment router — manages x402 micropayments and MPP sessions
   - KARST: Anomaly detection — flags outliers, fraud, environmental events

3. X402 MICROPAYMENTS (Stellar native)
   - Per-request payments for each water quality reading
   - MPP sessions for high-frequency monitoring
   - USDC settlement with PIX off-ramp for Brazilian producers
   - Fees ~US$ 0.00001 — viable for US$ 2-5 payments

STACK

- ZK Circuits: Noir + Barretenberg
- On-Chain Verification: Soroban (Rust), BN254 + Poseidon2
- Payments: x402 (per-request + MPP session)
- Agents: Rust (tokio)
- IoT Edge: ESP32 + WASM ZK prover
- Frontend: React + Vite + Tailwind
- Wallets: Freighter (priority 1) + WalletConnect (priority 2) + Klever (priority 3)

WHY STELLAR

Stellar is the only chain combining x402 + ZK verification + USDC + PIX off-ramp + negligible fees — exactly what high-frequency water PES requires:

| Feature | Stellar | Solana | EVM/Regen |
|---------|---------|--------|-----------|
| x402 native | ✅ Yes | ❌ No | ❌ No |
| ZK on-chain (BN254) | ✅ Yes (Protocol 25/26) | ⚠️ Partial | ⚠️ Via L2 |
| Fees | ~US$ 0.00001 | ~US$ 0.00025 | ~US$ 0.50-5.00 |
| PIX off-ramp | ✅ MoneyGram | ❌ No | ⚠️ Indirect |

ADOPTION MODEL: Web2 → Web2.5 → Web3

- Web2 (Months 1-6): SaaS for watershed managers — dashboard, reports, alerts. Blockchain invisible.
- Web2.5 (Months 6-12): Hybrid payments — producer receives PIX notification, backend uses Stellar. Blockchain transparent.
- Web3 (Months 12-24): Tokenized water credits — staking, marketplace, DAO governance. Blockchain native.

EXPANSION ROADMAP

- Phase 1 (Year 1-2): Water → Stellar → ZK + x402 + IoT
- Phase 2 (Year 2-3): Soil (composting, regeneration) → Stellar or EVM/Regen
- Phase 3 (Year 3-4): Air (quality, emissions) → Multi-chain
- Phase 4 (Year 4-5): Satellite (orbital data) → Agnostic

The modular architecture (agnostic agents, chain abstraction) enables replication to Solana and EVM/Regen in future phases — but we do NOT mix chains in the MVP. AQUIFER-Stellar is our star product.

### Tecnologias Usadas (Technologies Used)

- Stellar / Soroban
- Zero-Knowledge Proofs (Noir, Barretenberg)
- x402 Payment Protocol
- Rust
- React / Vite / Tailwind CSS
- IoT / ESP32
- WASM

### Problema que Resolve (Problem Solved)

Small rural producers in Brazil's Southeast cannot access water-based PES programs because:
1. Their data would be publicly exposed on blockchain
2. Onboarding requires KYC, bank accounts, and blockchain literacy
3. Intermediaries consume 30-50% of program value
4. Payments are delayed and irregular

AQUIFER solves this with ZK privacy, autonomous agents, and x402 micropayments — delivering environmental payments with zero friction.

### Solução (Solution)

AQUIFER provides a three-layer solution:

Layer 1 — Edge (IoT + ZK Proving):
- ESP32 sensors collect turbidity, pH, temperature, dissolved oxygen
- WASM ZK prover runs locally, generating UltraHonk proofs without exposing raw data

Layer 2 — Agents (Autonomous Intelligence):
- VADO: Validates ZK proofs via Soroban verifier contract, triggers payment
- RIVUS: Routes x402 MPP sessions, applies spending policies
- KARST: Monitors reading patterns, detects outliers, escalates to human review

Layer 3 — Stellar Settlement:
- Verifier Contract: BN254 + Poseidon2 verification
- PES Registry: Agreements, nullifiers, compliance tags
- Privacy Pool: Shielded deposits/withdrawals (SPP-inspired)
- ASP Merkle Trees: Certified producer membership + exclusion lists

### Impacto (Impact)

- 200,000 addressable producers in Brazil's Southeast
- 25,000 target producers by Year 5 (12.5% market penetration)
- 50,000 hectares monitored by Year 3
- 50 billion liters of water protected by Year 3
- 12,500 tons of CO2 reduction (estimated) by Year 3
- R$ 460 million annually in state-level PES revenue (2022, ANA)

---

## ABA 3: EQUIPE

### Membros

| Name | Role | Background |
|------|------|------------|
| **Catito Clarkson** | CTO / ZK Engineer / Soroban Dev | Marine biology, 20+ years agroecology, Rust/Stellar developer. Builder of stellarvallum (security scanner), zap-soroswap (liquidity automation), attentionpay (ARP on-chain). |
| **Ramon Porto** | CEO / Hydrology Lead | Environmental Manager, MSc candidate in Water Resources (UERJ), HYDRA research, W.A.T.A. experience, water resource management at AGEVAP. |

### Nota sobre a equipe

Catito and Ramon are co-founders of a startup developing environmental monitoring solutions. Catito brings deep technical expertise in Rust, Stellar/Soroban, ZK, and Web3 infrastructure. Ramon brings scientific rigor in hydrology, field research experience, and direct knowledge of Brazilian water resource management. Together they bridge ecological science and decentralized technology.

---

## ABA 4: CONTATO

### Email
catito@aquifer.eco
ramon@aquifer.eco

### Discord / Telegram
[Adicionar handles quando disponíveis]

---

## ABA 5: SUBMISSÃO

### Repositório GitHub
https://github.com/catitodev/aquifer-zk

### Vídeo de Demonstração
[Link do YouTube — preencher no dia 28-29 de junho]

### Material Adicional
- Whitepaper: [Link futuro]
- Pitch deck: [Link futuro]
- Demo: [Link futuro]

---

## NOTAS INTERNAS (não incluir no BUIDL)

### O que NÃO mencionar no pitch/BUIDL:
- ❌ Outras chains (Solana, EVM, Regen)
- ❌ MetaMask
- ❌ "Futuramente vamos portar para X"
- ❌ W.A.T.A. ou Hedera (ainda vinculados)
- ❌ HYDRA (ainda em pesquisa acadêmica)

### O que SEMPRE mencionar:
- ✅ Stellar + ZK + x402 + IoT = único no mercado
- ✅ Zero friction para produtores rurais
- ✅ Sudeste brasileiro como mercado inicial
- ✅ Web2 → Web2.5 → Web3 adoption model
- ✅ VADO, RIVUS, KARST agents
- ✅ 3 anos de pesquisa em recursos hídricos (sem citar HYDRA)
- ✅ Experiência prévia em Stellar (stellarvallum, zap-soroswap, attentionpay)

### Pitch de 2 minutos (para vídeo):

"In Brazil's Southeast, 200,000 small rural producers could be paid for protecting water sources. But 97%% never heard of blockchain, and the 3%% who have refuse because their data would be publicly exposed.

AQUIFER solves this with three technologies never combined before. IoT sensors generate Zero-Knowledge proofs locally — proving water is clean without revealing the data. Three autonomous agents — VADO, RIVUS, and KARST — validate, pay, and monitor 24/7. And x402 micropayments on Stellar deliver USDC to the producer's wallet with fees of US$ 0.00001.

The producer doesn't need KYC. Doesn't need a wallet. Doesn't need to understand blockchain. They just get a WhatsApp message: 'You received US$ 5.00 for protecting the spring this week.' And they can cash out to PIX in under two minutes.

Stellar is the only chain that makes this possible: native x402, native ZK verification, native USDC, and native PIX off-ramp. AQUIFER isn't a dashboard. It's living infrastructure — like the water flowing beneath the earth: autonomous, resilient, and regenerative."

---

*Documento preparado para Stellar Hacks: Real-World ZK | DoraHacks*
*Data: 22 de junho de 2026*
*Licença: CC BY-NC-SA 4.0*
