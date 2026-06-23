# Tasks — AQUIFER MVP

## Task 1: Configuração .kiro/ e infraestrutura base

- [x] 1.1 Criar `.kiro/context.md` com contexto base do projeto (~500 tokens)
- [x] 1.2 Criar `.kiro/skills/noir-zk.md`
- [x] 1.3 Criar `.kiro/skills/soroban-rust.md`
- [x] 1.4 Criar `.kiro/skills/x402-payments.md`
- [x] 1.5 Criar `.kiro/skills/stellar-zk.md`
- [x] 1.6 Criar `.kiro/steerings/code-style.md`
- [x] 1.7 Criar `.kiro/steerings/security.md`
- [x] 1.8 Criar `.kiro/steerings/no-ai-traces.md`
- [x] 1.9 Criar `.kiro/tasks/t01-zk-circuit-compliance.md` até `t07-frontend-dashboard.md`
- [x] 1.10 Criar `config/.env.example` com todas as variáveis necessárias
- [x] 1.11 Atualizar `.gitignore` para proteger `.env.local`, `config/secrets/`, artefatos de build

## Task 2: Circuito ZK — aquifer-zk

Depende de: Task 1

- [x] 2.1 Criar estrutura de diretórios `crates/aquifer-zk/circuits/aquifer_compliance/src/`
- [x] 2.2 Criar `Nargo.toml` para o circuito
- [x] 2.3 Implementar `main.nr` com 30 leituras privadas, threshold público, hash Poseidon2
- [x] 2.4 Implementar função auxiliar `compute_average` em Noir
- [x] 2.5 Adicionar constraints: `avg >= 2` e `avg <= threshold`
- [x] 2.6 Criar `crates/aquifer-zk/src/lib.rs` com tipos `ComplianceInput` e `ComplianceProof`
- [x] 2.7 Criar `crates/aquifer-zk/src/prover.rs` com interface para gerar provas
- [x] 2.8 Adicionar dependências ao `Cargo.toml` do crate (`serde`, `hex`)
- [x] 2.9 Criar `crates/aquifer-zk/tests/compliance_test.rs` com testes unitários
- [x] 2.10 Adicionar property-based tests com `proptest` para compliance invariants

## Task 3: Contrato Soroban Verifier — aquifer-soroban

Depende de: Task 2

- [x] 3.1 Criar `crates/aquifer-soroban/src/lib.rs` com struct `VerifierContract`
- [x] 3.2 Implementar `verify()` usando `env.crypto().bn254_pairing_check()`
- [x] 3.3 Implementar storage de `ComplianceRecord` no contrato
- [x] 3.4 Implementar `get_compliance()` e `list_compliant()` como funções de leitura
- [x] 3.5 Emitir eventos `compliance_verified` e `compliance_rejected`
- [x] 3.6 Adicionar `require_auth` para funções que modificam estado
- [x] 3.7 Criar `crates/aquifer-soroban/src/types.rs` com structs de dados
- [x] 3.8 Criar `crates/aquifer-soroban/src/error.rs` com enum `ContractError`
- [x] 3.9 Criar testes unitários inline (`#[cfg(test)]`) cobrindo verify válido e inválido
- [x] 3.10 Criar `crates/aquifer-soroban/tests/verifier_test.rs` com integration tests via `soroban-sdk/testutils`

## Task 4: Crate aquifer-zap (PES Registry + Privacy Pool)

Depende de: Task 3

- [x] 4.1 Criar `crates/aquifer-zap/src/lib.rs` com `PesRegistryContract`
- [x] 4.2 Implementar `register_agreement()` com nullifier para evitar double-spend
- [x] 4.3 Implementar `query_compliance()` que consulta o VerifierContract
- [x] 4.4 Criar `crates/aquifer-zap/src/privacy_pool.rs` com depósito/saque shielded
- [x] 4.5 Implementar Merkle tree simples para ASP membership
- [x] 4.6 Criar testes unitários e de integração

## Task 5: x402 Facilitator — aquifer-x402

Depende de: Task 1

- [x] 5.1 Criar `crates/aquifer-x402/src/lib.rs` com tipos e traits públicos
- [x] 5.2 Criar `crates/aquifer-x402/src/error.rs` com `X402Error` enum
- [x] 5.3 Criar `crates/aquifer-x402/src/facilitator.rs` com lógica de verificação de pagamento
- [x] 5.4 Criar `crates/aquifer-x402/src/mpp.rs` com gerenciamento de sessões MPP
- [x] 5.5 Criar `crates/aquifer-x402/src/server.rs` com servidor HTTP usando `axum`
- [x] 5.6 Adicionar middleware de verificação x402 no servidor
- [x] 5.7 Adicionar rate limiting (100 req/min por IP)
- [x] 5.8 Adicionar CORS configurável via env var
- [x] 5.9 Adicionar dependências ao `Cargo.toml`: `axum`, `tower`, `tower-http`
- [x] 5.10 Criar testes unitários para facilitator e mpp
- [x] 5.11 Criar integration test do servidor HTTP com mock de pagamento Stellar

## Task 6: Módulo compartilhado dos agentes

Depende de: Task 1

- [x] 6.1 Criar `crates/aquifer-agent/src/shared/mod.rs`
- [x] 6.2 Criar `crates/aquifer-agent/src/shared/config.rs` com leitura de env vars
- [x] 6.3 Criar `crates/aquifer-agent/src/shared/error.rs` com `AgentError` enum
- [x] 6.4 Criar `crates/aquifer-agent/src/shared/stellar.rs` com cliente Stellar RPC
- [x] 6.5 Criar `crates/aquifer-agent/src/shared/channel.rs` com canais tokio entre agentes
- [x] 6.6 Criar `crates/aquifer-agent/src/shared/types.rs` com `ZkProof`, `PaymentTrigger`, `WaterReading`
- [x] 6.7 Atualizar `Cargo.toml` do agente: adicionar `uuid`, `chrono`, `reqwest`, `thiserror`
- [x] 6.8 Criar testes unitários para config e tipos

## Task 7: Agente VADO

Depende de: Task 3, Task 6

- [x] 7.1 Implementar `crates/aquifer-agent/src/vado/main.rs` com loop principal tokio
- [x] 7.2 Implementar `poll_edge_endpoint()` com cliente HTTP e deserialização de provas
- [x] 7.3 Implementar `verify_soroban()` chamando contrato via Stellar RPC
- [x] 7.4 Implementar retry com backoff exponencial (3 tentativas)
- [x] 7.5 Implementar `log_decision()` com tracing estruturado
- [x] 7.6 Integrar envio de trigger para RIVUS via canal tokio
- [x] 7.7 Integrar envio de leitura para KARST via canal tokio
- [x] 7.8 Medir e garantir latência < 5s por prova
- [x] 7.9 Criar testes unitários com mock do endpoint edge e do contrato Soroban

## Task 8: Agente RIVUS

Depende de: Task 5, Task 6

- [x] 8.1 Implementar `crates/aquifer-agent/src/rivus/main.rs` com loop de recebimento
- [x] 8.2 Implementar gerenciamento de sessões MPP com persistência em memória
- [x] 8.3 Implementar `build_x402_payment()` construindo transação Stellar
- [x] 8.4 Implementar `submit_stellar()` com assinatura via chave facilitator
- [x] 8.5 Implementar `notify_webhook()` com retry em caso de falha
- [x] 8.6 Implementar fila de pagamentos pendentes com `tokio::sync::mpsc`
- [x] 8.7 Garantir processamento < 2s por pagamento
- [x] 8.8 Criar testes unitários com mock do x402 server e webhook

## Task 9: Agente KARST

Depende de: Task 6

- [x] 9.1 Implementar `crates/aquifer-agent/src/karst/main.rs` com loop de análise
- [x] 9.2 Implementar cálculo de z-score sobre série histórica
- [x] 9.3 Implementar detecção de sensor travado (leituras idênticas repetidas)
- [x] 9.4 Implementar detecção de salto impossível (> 5 desvios padrão em sequência)
- [x] 9.5 Implementar detecção de ausência de variação por > 24h
- [x] 9.6 Implementar `escalate_webhook()` com payload estruturado
- [x] 9.7 Criar testes unitários com datasets de anomalias conhecidas
- [x] 9.8 Validar taxa de falsos positivos < 5% sobre conjunto de teste

## Task 10: Frontend Dashboard — aquifer-app

Depende de: Task 1

- [x] 10.1 Criar `tsconfig.json` e `vite.config.ts`
- [x] 10.2 Criar `tailwind.config.js` com paleta de cores AQUIFER
- [x] 10.3 Criar `index.html` e `src/main.tsx`
- [x] 10.4 Criar `src/types/index.ts` com todos os tipos TypeScript do projeto
- [x] 10.5 Criar `src/wallets/interface.ts` com `WalletConnector` interface
- [x] 10.6 Criar `src/wallets/freighter.ts` implementando `WalletConnector` via `@stellar/freighter-api`
- [x] 10.7 Criar `src/hooks/useWallet.ts`
- [x] 10.8 Criar `src/hooks/useReadings.ts` com polling de dados
- [x] 10.9 Criar `src/hooks/useAgentHealth.ts`
- [x] 10.10 Criar componentes UI: `Card.tsx`, `Badge.tsx`, `Spinner.tsx`
- [x] 10.11 Criar `WaterQualityChart.tsx` com gráficos de turbidez, pH, temperatura, OD
- [x] 10.12 Criar `ComplianceStatus.tsx` com status atual e histórico
- [x] 10.13 Criar `PaymentHistory.tsx` com lista de transações x402
- [x] 10.14 Criar `AgentHealth.tsx` com status VADO, RIVUS, KARST
- [x] 10.15 Criar `Header.tsx` com conexão de wallet e ThemeToggle
- [x] 10.16 Criar páginas `Dashboard.tsx`, `Producers.tsx`, `Payments.tsx`
- [x] 10.17 Criar `App.tsx` com roteamento e ThemeProvider
- [x] 10.18 Validar responsividade mobile (sm/md/lg)
- [x] 10.19 Validar dark/light mode

## Task 11: Edge agent — aquifer-edge

Depende de: Task 2

- [x] 11.1 Criar `crates/aquifer-edge/src/lib.rs` com tipos de leitura de sensor
- [x] 11.2 Criar `crates/aquifer-edge/src/sensor.rs` com interface de leitura (turbidez, pH, temp, OD)
- [x] 11.3 Criar `crates/aquifer-edge/src/prover.rs` que chama o circuito ZK via aquifer-zk
- [x] 11.4 Criar `crates/aquifer-edge/src/uploader.rs` que envia prova para endpoint VADO
- [x] 11.5 Adicionar feature flags: `native` (dev/test) e `wasm` (ESP32/browser)
- [x] 11.6 Criar testes com sensores simulados

## Task 12: CI/CD e qualidade

Depende de: Tasks 2-11

- [x] 12.1 Criar/atualizar `.github/workflows/ci.yml` com jobs Rust e Frontend
- [x] 12.2 Configurar `cargo fmt --check` e `cargo clippy --deny warnings`
- [x] 12.3 Configurar `cargo test --workspace`
- [x] 12.4 Configurar build do frontend com `tsc --noEmit && vite build`
- [x] 12.5 Criar `.git/hooks/pre-commit` bloqueando traces de IA e secrets hardcoded
- [x] 12.6 Garantir que todos os crates compilam sem warnings
- [x] 12.7 Garantir cobertura de testes > 80% nos crates principais


## Task CT: Integração Confidential Tokens (OpenZeppelin/SDF)

- [x] CT-1 Upgrade Soroban SDK 22 → 26 em aquifer-soroban e aquifer-zap
- [x] CT-2 Criar módulo `confidential.rs` com bridge para CT (ConfidentialBridge)
- [x] CT-3 Implementar `EnvironmentalCompliance` trait para hooks do CT
- [x] CT-4 Adaptar verificador para interface compatível com OpenZeppelin verifier
- [x] CT-5 Implementar `deposit_pes_payment` e `transfer_to_producer` via CT
- [ ] CT-6 Integrar x402 com Confidential Token (RIVUS chama CT para transferência)
- [ ] CT-7 Atualizar eventos e logs (CT events → webhook WhatsApp)
- [ ] CT-8 Testes de integração end-to-end (sensor → proof → VADO → CT → RIVUS)
- [ ] CT-9 Testes de segurança (rejeição de proofs inválidos, compliance gates)
- [x] CT-10 Atualizar documentação (README, ARCHITECTURE)
- [ ] CT-11 Deploy na testnet Stellar (contratos adaptados)
