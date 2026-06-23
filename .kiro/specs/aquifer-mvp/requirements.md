# Requisitos — AQUIFER MVP

## Visão Geral

AQUIFER é uma infraestrutura de monitoramento hídrico que combina ZK proofs, agentes autônomos e micropagamentos x402 na Stellar para viabilizar Pagamentos por Serviços Ambientais (PES) hídricos com zero fricção para produtores rurais brasileiros.

---

## 1. Circuito ZK — aquifer-zk

### RF-01
**Quando** o circuito `aquifer_compliance` receber 30 leituras de turbidez (privadas) e um threshold (público), **o sistema deve** calcular a média e gerar um compliance hash público sem expor as leituras individuais.

### RF-02
**O sistema deve** aplicar duas constraints: média <= threshold (compliance ambiental) e média >= 2 (sanity check contra leituras zeradas).

### RF-03
**Quando** o circuito for compilado com `nargo compile`, **o sistema deve** produzir artefatos de verificação compatíveis com Barretenberg UltraHonk.

### RF-04
**O sistema deve** expor uma interface WASM (`bb.js`) para geração de provas no edge (navegador ou dispositivo ESP32).

---

## 2. Contrato Soroban Verifier — aquifer-soroban

### RF-05
**Quando** o contrato `VerifierContract` receber uma prova UltraHonk e entradas públicas, **o sistema deve** verificá-la usando host functions BN254 + Poseidon2 do Soroban Protocol 25/26.

### RF-06
**Quando** uma prova válida for verificada, **o sistema deve** armazenar o resultado de compliance no estado do contrato associado ao produtor (endereço Stellar).

### RF-07
**Quando** uma prova inválida for submetida, **o sistema deve** rejeitar a transação e retornar erro sem modificar o estado.

### RF-08
**O sistema deve** emitir eventos Soroban (`compliance_verified`, `compliance_rejected`) para consumo pelos agentes off-chain.

### RF-09
**O sistema deve** ser deployável na Stellar testnet via `stellar contract deploy`.

---

## 3. x402 Facilitator — aquifer-x402

### RF-10
**Quando** uma requisição HTTP chegar sem header `X-Payment`, **o sistema deve** retornar HTTP 402 com o payload de requisição de pagamento (amount, asset, network, facilitator address).

### RF-11
**Quando** uma requisição HTTP chegar com header `X-Payment` válido, **o sistema deve** verificar o pagamento USDC na Stellar e retornar HTTP 200 com os dados solicitados.

### RF-12
**O sistema deve** suportar MPP (Multi-Payment Protocol) para sessões de alta frequência, agrupando múltiplas requisições em um único settlement.

### RF-13
**O sistema deve** ser o facilitator que paga as fees de transação Stellar, nunca o usuário final.

---

## 4. Agente VADO — Compliance

### RF-14
**O sistema deve** fazer polling de provas ZK pendentes de dispositivos edge via endpoint HTTP configurável.

### RF-15
**Quando** uma prova for recebida, **o sistema deve** verificá-la no contrato Soroban em menos de 5 segundos.

### RF-16
**Quando** a verificação for bem-sucedida, **o sistema deve** enviar um trigger de pagamento para o agente RIVUS via canal interno.

### RF-17
**O sistema deve** registrar cada decisão (válida/inválida) em log estruturado com timestamp, producer_id (hashed) e proof_hash.

### RF-18
**Quando** ocorrer falha de rede, **o sistema deve** retentar a verificação até 3 vezes com backoff exponencial antes de registrar falha.

---

## 5. Agente RIVUS — Pagamentos

### RF-19
**Quando** receber trigger de pagamento do VADO, **o sistema deve** processar o micropagamento USDC via x402 em menos de 2 segundos.

### RF-20
**O sistema deve** gerenciar sessões MPP x402, agrupando pagamentos de alta frequência do mesmo produtor para reduzir fees.

### RF-21
**Quando** o pagamento for confirmado na Stellar, **o sistema deve** enviar notificação via webhook configurável (WhatsApp/PIX off-ramp).

### RF-22
**O sistema deve** manter fila de pagamentos pendentes com persistência em caso de reinicialização.

---

## 6. Agente KARST — Detecção de Anomalias

### RF-23
**O sistema deve** manter histórico de leituras por produtor e calcular z-score de cada nova leitura em relação à série histórica.

### RF-24
**Quando** o z-score de uma leitura ultrapassar 3, **o sistema deve** classificar como outlier e registrar a anomalia.

### RF-25
**O sistema deve** detectar padrões de fraude: leituras idênticas repetidas (sensor travado), saltos impossíveis (> 5 desvios padrão em sequência), e ausência de variação por mais de 24h.

### RF-26
**Quando** uma anomalia for detectada, **o sistema deve** escalar para revisão humana em menos de 1 minuto via webhook.

### RF-27
**A taxa de falsos positivos deve** ser menor que 5% medida sobre o conjunto de dados de teste.

---

## 7. Frontend Dashboard — aquifer-app

### RF-28
**O sistema deve** permitir conexão com carteira Freighter via `@stellar/freighter-api`.

### RF-29
**O sistema deve** exibir gráficos de qualidade da água em tempo real (turbidez, pH, temperatura, OD) por produtor.

### RF-30
**O sistema deve** exibir status de compliance atual e histórico por produtor, sem expor dados brutos.

### RF-31
**O sistema deve** exibir histórico de pagamentos e status de cada transação x402.

### RF-32
**O sistema deve** exibir painel de saúde dos agentes (VADO, RIVUS, KARST) com status e métricas.

### RF-33
**O sistema deve** ser responsivo para mobile (breakpoints Tailwind: sm, md, lg) e suportar dark/light mode.

### RF-34
**O sistema deve** funcionar offline para visualização de dados em cache, sincronizando quando a conexão retornar.

---

## 8. Configuração .kiro/

### RF-35
**O sistema deve** ter um arquivo `.kiro/context.md` com contexto base do projeto (~500 tokens) carregado automaticamente pelo IDE.

### RF-36
**O sistema deve** ter skills ativáveis sob demanda: `noir-zk.md`, `soroban-rust.md`, `x402-payments.md`, `stellar-zk.md`.

### RF-37
**O sistema deve** ter task files para cada componente: `t01` a `t07`.

### RF-38
**O sistema deve** ter steering files: `code-style.md`, `security.md`, `no-ai-traces.md`.

---

## 9. Infraestrutura e Qualidade

### RF-39
**O sistema deve** ter cobertura de testes unitários superior a 80% em cada crate Rust.

### RF-40
**O sistema deve** ter testes de integração cobrindo o fluxo completo: sensor → ZK proof → VADO → RIVUS → pagamento confirmado.

### RF-41
**O sistema deve** ter pipeline CI/CD no GitHub Actions executando `cargo fmt`, `cargo clippy --deny warnings`, `cargo test` e build do frontend.

### RF-42
**O sistema deve** ter arquivo `.env.example` com todas as variáveis de ambiente necessárias, sem valores reais.

### RF-43
**O sistema nunca deve** commitar chaves privadas, seeds, tokens de API ou dados reais de produtores.
