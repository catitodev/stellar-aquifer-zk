#[path = "../shared/mod.rs"]
mod shared;

use std::time::Instant;

use shared::config::VadoConfig;
use shared::error::AgentError;
use shared::stellar::StellarClient;
use shared::types::{PaymentTrigger, VerificationResult, WaterReading, ZkProof};

use chrono::Utc;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

/// Faz polling do endpoint edge para buscar provas pendentes
async fn poll_edge_endpoint(
    http_client: &reqwest::Client,
    endpoint: &str,
) -> Result<Vec<ZkProof>, AgentError> {
    let response = http_client
        .get(endpoint)
        .send()
        .await
        .map_err(AgentError::Http)?;

    if !response.status().is_success() {
        return Ok(Vec::new());
    }

    let proofs: Vec<ZkProof> = response.json().await.map_err(AgentError::Http)?;
    Ok(proofs)
}

/// Verifica prova no contrato Soroban com retry
async fn verify_with_retry(
    stellar: &StellarClient,
    config: &VadoConfig,
    proof: &ZkProof,
) -> Result<bool, AgentError> {
    let mut attempts = 0;
    let mut delay = config.retry_base_delay_ms;

    loop {
        attempts += 1;
        match stellar
            .invoke_verify(
                &config.verifier_contract_id,
                &proof.producer,
                &proof.proof_bytes,
                &proof.public_inputs,
            )
            .await
        {
            Ok(result) => return Ok(result),
            Err(e) if attempts >= config.retry_max => {
                return Err(e);
            }
            Err(e) => {
                warn!(
                    attempt = attempts,
                    max = config.retry_max,
                    error = %e,
                    "verification retry"
                );
                tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                delay *= 2; // backoff exponencial
            }
        }
    }
}

/// Registra decisão de verificação
fn log_decision(result: &VerificationResult) {
    if result.valid {
        info!(
            proof_id = %result.proof_id,
            producer_hash = %&result.producer[..8.min(result.producer.len())],
            latency_ms = result.latency_ms,
            "compliance verified"
        );
    } else {
        warn!(
            proof_id = %result.proof_id,
            producer_hash = %&result.producer[..8.min(result.producer.len())],
            latency_ms = result.latency_ms,
            "compliance rejected"
        );
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("aquifer_agent=info".parse().unwrap()),
        )
        .json()
        .init();

    info!("VADO compliance agent starting");

    let config = match VadoConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!(error = %e, "failed to load configuration");
            std::process::exit(1);
        }
    };

    let stellar = StellarClient::new(&config.stellar_rpc_url);
    let http_client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("failed to build HTTP client");

    // Canais para RIVUS e KARST (em modo standalone, ficam sem consumidor)
    let (payment_tx, mut _payment_rx) = mpsc::channel::<PaymentTrigger>(256);
    let (reading_tx, mut _reading_rx) = mpsc::channel::<WaterReading>(256);

    let interval = std::time::Duration::from_secs(config.poll_interval_secs);

    loop {
        match poll_edge_endpoint(&http_client, &config.edge_endpoint).await {
            Ok(proofs) if proofs.is_empty() => {}
            Ok(proofs) => {
                info!(count = proofs.len(), "received proofs from edge");

                for proof in proofs {
                    let start = Instant::now();

                    let valid = match verify_with_retry(&stellar, &config, &proof).await {
                        Ok(v) => v,
                        Err(e) => {
                            error!(
                                proof_id = %proof.id,
                                error = %e,
                                "verification failed after retries"
                            );
                            false
                        }
                    };

                    let latency_ms = start.elapsed().as_millis() as u64;

                    let result = VerificationResult {
                        proof_id: proof.id,
                        producer: proof.producer.clone(),
                        valid,
                        verified_at: Utc::now(),
                        latency_ms,
                    };

                    log_decision(&result);

                    if valid {
                        let trigger = PaymentTrigger::new(
                            proof.producer.clone(),
                            5.0, // RIVUS_PAYMENT_AMOUNT_USDC default
                            proof.id,
                        );
                        let _ = payment_tx.send(trigger).await;
                    }

                    // Envia leitura simulada para KARST
                    let reading = WaterReading {
                        producer: proof.producer,
                        turbidity: 0.0, // Extraído dos public_inputs em produção
                        ph: 0.0,
                        temperature: 0.0,
                        dissolved_oxygen: 0.0,
                        timestamp: Utc::now(),
                    };
                    let _ = reading_tx.send(reading).await;
                }
            }
            Err(e) => {
                warn!(error = %e, "failed to poll edge endpoint");
            }
        }

        tokio::time::sleep(interval).await;
    }
}
