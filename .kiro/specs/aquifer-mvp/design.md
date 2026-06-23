# Design Técnico — AQUIFER MVP

## 1. Visão da Arquitetura

```
┌─────────────────────────────────────────────────────────────────┐
│  LAYER 4: Application                                           │
│  aquifer-app (React + Vite + TypeScript + Tailwind)             │
│  Dashboard · Freighter Wallet · Real-time charts                │
└───────────────────────────────┬─────────────────────────────────┘
                                │ REST/WebSocket
┌───────────────────────────────▼─────────────────────────────────┐
│  LAYER 2: Agents                                                │
│  VADO (compliance) · RIVUS (payments) · KARST (anomaly)         │
│  aquifer-agent crate — Rust + tokio                             │
└──────────┬──────────────────┬────────────────────┬──────────────┘
           │ Soroban RPC      │ x402 HTTP           │ Internal chan
┌──────────▼──────────┐ ┌─────▼───────────┐ ┌──────▼──────────────┐
│  LAYER 3: Stellar   │ │  aquifer-x402   │ │  KARST analytics    │
│  Soroban Verifier   │ │  Facilitator    │ │  (in-process)       │
│  PES Registry       │ │  MPP Sessions   │ └─────────────────────┘
│  Privacy Pool       │ └─────────────────┘
└──────────▲──────────┘
           │ ZK Proof
┌──────────┴──────────┐
│  LAYER 1: Edge      │
│  IoT Sensor / Tech  │
│  WASM ZK Prover     │
│  aquifer-zk crate   │
└─────────────────────┘
```

---

## 2. Circuito ZK — aquifer-zk

### 2.1 Estrutura de arquivos
```
crates/aquifer-zk/
├── Cargo.toml
├── circuits/
│   └── aquifer_compliance/
│       ├── Nargo.toml
│       └── src/
│           └── main.nr
├── src/
│   ├── lib.rs          # Re-exports + tipos Rust
│   └── prover.rs       # Interface WASM/nativa
└── tests/
    └── compliance_test.rs
```

### 2.2 Interface do circuito Noir
```noir
// Entradas privadas: leituras de sensores
// Entradas públicas: threshold, compliance_hash esperado
fn main(
    readings: [Field; 30],        // privado
    threshold: pub Field,          // público
    compliance_hash: pub Field,    // público (output esperado)
) -> pub bool {
    let sum = readings.fold(0, |acc, r| acc + r);
    let avg = sum / 30;
    assert(avg >= 2);              // sanity: não zero
    assert(avg <= threshold);      // compliance
    let hash = std::hash::poseidon2([avg, threshold]);
    hash == compliance_hash
}
```

### 2.3 Tipos Rust (lib.rs)
```rust
pub struct ComplianceInput {
    pub readings: [u64; 30],
    pub threshold: u64,
}

pub struct ComplianceProof {
    pub proof_bytes: Vec<u8>,
    pub compliance_hash: [u8; 32],
    pub public_inputs: Vec<u8>,
}
```

---

## 3. Contrato Soroban Verifier — aquifer-soroban

### 3.1 Estrutura de arquivos
```
crates/aquifer-soroban/
├── Cargo.toml
├── src/
│   └── lib.rs          # Contrato principal
└── tests/
    └── verifier_test.rs
```

### 3.2 Interface do contrato
```rust
pub trait VerifierInterface {
    fn verify(env: Env, producer: Address, proof: Bytes, public_inputs: Bytes) -> bool;
    fn get_compliance(env: Env, producer: Address) -> Option<ComplianceRecord>;
    fn list_compliant(env: Env) -> Vec<Address>;
}

pub struct ComplianceRecord {
    pub producer: Address,
    pub compliance_hash: BytesN<32>,
    pub timestamp: u64,
    pub valid: bool,
}
```

### 3.3 Eventos emitidos
- `compliance_verified` → `{ producer, compliance_hash, timestamp }`
- `compliance_rejected` → `{ producer, reason, timestamp }`

---

## 4. x402 Facilitator — aquifer-x402

### 4.1 Estrutura de arquivos
```
crates/aquifer-x402/
├── Cargo.toml
└── src/
    ├── lib.rs          # Tipos e traits
    ├── server.rs       # Servidor HTTP (axum)
    ├── facilitator.rs  # Lógica de verificação
    └── mpp.rs          # Session batching
```

### 4.2 Fluxo de pagamento
```
Client                    Facilitator              Stellar
  │                           │                       │
  ├──GET /api/readings──────►│                       │
  │                           ├──(sem pagamento)      │
  │◄──402 {amount, asset}────┤                       │
  │                           │                       │
  ├──GET /api/readings──────►│                       │
  │  X-Payment: <header>      ├──verify payment──────►│
  │                           │◄──confirmed───────────┤
  │◄──200 {data}─────────────┤                       │
```

### 4.3 Struct de configuração
```rust
pub struct FacilitatorConfig {
    pub stellar_rpc_url: String,
    pub facilitator_address: String,
    pub facilitator_secret: String,  // de env var
    pub usdc_asset_code: String,
    pub payment_amount: i64,         // em stroops
    pub mpp_batch_size: usize,
    pub mpp_timeout_secs: u64,
}
```

---

## 5. Agentes — aquifer-agent

### 5.1 Estrutura compartilhada
```
crates/aquifer-agent/
├── Cargo.toml
└── src/
    ├── shared/
    │   ├── mod.rs
    │   ├── config.rs       # Config via env vars
    │   ├── error.rs        # AgentError enum
    │   ├── stellar.rs      # Cliente Stellar RPC
    │   └── channel.rs      # Canais tokio entre agentes
    ├── vado/
    │   └── main.rs
    ├── rivus/
    │   └── main.rs
    └── karst/
        └── main.rs
```

### 5.2 VADO — fluxo interno
```
loop(interval=5s):
    proofs = poll_edge_endpoint()
    for proof in proofs:
        result = verify_soroban(proof)
        log_decision(proof.id, result)
        if result.valid:
            send_payment_trigger(RIVUS_CHANNEL, proof.producer)
        karst_channel.send(Reading { producer, value, timestamp })
```

### 5.3 RIVUS — fluxo interno
```
loop:
    trigger = payment_channel.recv()
    session = get_or_create_mpp_session(trigger.producer)
    session.add(trigger)
    if session.should_settle():
        tx = build_x402_payment(session)
        result = submit_stellar(tx)
        notify_webhook(trigger.producer, result)
        persist_payment_record(result)
```

### 5.4 KARST — fluxo interno
```
loop:
    reading = readings_channel.recv()
    history = load_history(reading.producer)
    z = zscore(reading.value, history)
    history.push(reading)
    save_history(history)
    if z > 3.0 or is_fraud_pattern(history):
        escalate_webhook(reading.producer, z)
```

### 5.5 Tipos compartilhados
```rust
pub struct ZkProof {
    pub id: Uuid,
    pub producer: String,         // Stellar address (hashed para logs)
    pub proof_bytes: Vec<u8>,
    pub public_inputs: Vec<u8>,
    pub submitted_at: DateTime<Utc>,
}

pub struct PaymentTrigger {
    pub producer: String,
    pub amount_usdc: f64,
    pub proof_id: Uuid,
}

pub struct WaterReading {
    pub producer: String,
    pub turbidity: f64,
    pub ph: f64,
    pub temperature: f64,
    pub dissolved_oxygen: f64,
    pub timestamp: DateTime<Utc>,
}
```

---

## 6. Frontend Dashboard — aquifer-app

### 6.1 Estrutura de arquivos
```
crates/aquifer-app/
├── package.json
├── tsconfig.json
├── vite.config.ts
├── tailwind.config.js
├── index.html
└── src/
    ├── main.tsx
    ├── App.tsx
    ├── types/
    │   └── index.ts
    ├── wallets/
    │   ├── interface.ts        # WalletConnector interface
    │   └── freighter.ts        # Freighter implementation
    ├── hooks/
    │   ├── useWallet.ts
    │   ├── useReadings.ts
    │   └── useAgentHealth.ts
    ├── components/
    │   ├── layout/
    │   │   ├── Header.tsx
    │   │   ├── Sidebar.tsx
    │   │   └── ThemeToggle.tsx
    │   ├── dashboard/
    │   │   ├── WaterQualityChart.tsx
    │   │   ├── ComplianceStatus.tsx
    │   │   ├── PaymentHistory.tsx
    │   │   └── AgentHealth.tsx
    │   └── ui/
    │       ├── Card.tsx
    │       ├── Badge.tsx
    │       └── Spinner.tsx
    └── pages/
        ├── Dashboard.tsx
        ├── Producers.tsx
        └── Payments.tsx
```

### 6.2 Interface WalletConnector
```typescript
export interface WalletConnector {
  connect(): Promise<string>;        // retorna public key
  disconnect(): Promise<void>;
  getAddress(): Promise<string>;
  getNetwork(): Promise<'testnet' | 'mainnet'>;
  isAvailable(): boolean;
  signTransaction(xdr: string): Promise<string>;
}
```

### 6.3 Paleta de cores (Tailwind)
- Primary: `aquifer-blue` → `#0ea5e9` (sky-500)
- Success/Compliance: `emerald-500`
- Warning/Anomaly: `amber-500`
- Error/Rejected: `rose-500`
- Background dark: `slate-900`
- Background light: `white`

---

## 7. Configuração .kiro/

### 7.1 Estrutura
```
.kiro/
├── context.md
├── skills/
│   ├── noir-zk.md
│   ├── soroban-rust.md
│   ├── x402-payments.md
│   └── stellar-zk.md
├── tasks/
│   ├── t01-zk-circuit-compliance.md
│   ├── t02-soroban-verifier.md
│   ├── t03-x402-facilitator.md
│   ├── t04-vado-agent.md
│   ├── t05-rivus-agent.md
│   ├── t06-karst-agent.md
│   └── t07-frontend-dashboard.md
└── steerings/
    ├── code-style.md
    ├── security.md
    └── no-ai-traces.md
```

---

## 8. CI/CD — GitHub Actions

### 8.1 Workflow: ci.yml
```yaml
on: [push, pull_request]
jobs:
  rust:
    - cargo fmt --check
    - cargo clippy --deny warnings
    - cargo test --workspace
  frontend:
    - tsc --noEmit
    - vite build
  security:
    - grep -r "AI\|LLM\|Claude\|generated" src/ → fail if found
```

---

## 9. Variáveis de Ambiente (.env.example)

```env
# Stellar Network
STELLAR_NETWORK=testnet
STELLAR_RPC_URL=https://soroban-testnet.stellar.org
STELLAR_HORIZON_URL=https://horizon-testnet.stellar.org

# Facilitator
FACILITATOR_ADDRESS=GXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
FACILITATOR_SECRET=SXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
USDC_ASSET_CODE=USDC
USDC_ISSUER=GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5

# Verifier Contract
VERIFIER_CONTRACT_ID=CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX

# Agents
VADO_POLL_INTERVAL_SECS=5
VADO_EDGE_ENDPOINT=http://localhost:8080/proofs
RIVUS_WEBHOOK_URL=https://example.com/webhook/payment
KARST_WEBHOOK_URL=https://example.com/webhook/anomaly
KARST_ZSCORE_THRESHOLD=3.0

# Frontend
VITE_STELLAR_NETWORK=testnet
VITE_VERIFIER_CONTRACT_ID=CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX
VITE_API_BASE_URL=http://localhost:3000
```

---

## 10. Segurança

- Todas as chaves privadas lidas de variáveis de ambiente
- Logs nunca expõem chaves ou endereços completos de produtores (somente hash)
- Soroban `require_auth` em funções que modificam estado
- Rate limiting no servidor x402 (100 req/min por IP)
- CORS configurado no servidor x402
- CSP headers no frontend via Vite
- Pre-commit hook bloqueia traces de IA e secrets hardcoded
