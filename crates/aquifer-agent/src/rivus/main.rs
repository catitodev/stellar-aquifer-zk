#[path = "../shared/mod.rs"]
mod shared;

use shared::config::RivusConfig;
use shared::types::PaymentTrigger;

use tokio::sync::mpsc;
use tracing::{error, info, warn};

/// Envia notificação via webhook
async fn notify_webhook(
    http_client: &reqwest::Client,
    url: &str,
    producer: &str,
    amount: f64,
) -> Result<(), shared::error::AgentError> {
    let payload = serde_json::json!({
        "event": "payment_confirmed",
        "producer": &producer[..8.min(producer.len())],
        "amount_usdc": amount,
        "timestamp": chrono::Utc::now().to_rfc3339()
    });

    let response = http_client
        .post(url)
        .json(&payload)
        .send()
        .await
        .map_err(shared::error::AgentError::Http)?;

    if !response.status().is_success() {
        return Err(shared::error::AgentError::WebhookFailed(format!(
            "webhook returned {}",
            response.status()
        )));
    }

    Ok(())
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

    info!("RIVUS payment router agent starting");

    let config = match RivusConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!(error = %e, "failed to load configuration");
            std::process::exit(1);
        }
    };

    let http_client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("failed to build HTTP client");

    // Canal de pagamentos (em modo standalone, sem produtor)
    let (_payment_tx, mut payment_rx) = mpsc::channel::<PaymentTrigger>(256);

    info!("waiting for payment triggers");

    while let Some(trigger) = payment_rx.recv().await {
        let start = std::time::Instant::now();

        info!(
            producer_hash = %&trigger.producer[..8.min(trigger.producer.len())],
            amount = trigger.amount_usdc,
            proof_id = %trigger.proof_id,
            "processing payment"
        );

        // Submete pagamento x402 (simulado para MVP)
        // Em produção: constrói transação Stellar e submete
        let payment_success = true;

        if payment_success {
            // Notifica via webhook
            match notify_webhook(
                &http_client,
                &config.webhook_url,
                &trigger.producer,
                trigger.amount_usdc,
            )
            .await
            {
                Ok(_) => {
                    info!(
                        producer_hash = %&trigger.producer[..8.min(trigger.producer.len())],
                        latency_ms = start.elapsed().as_millis() as u64,
                        "payment confirmed and notified"
                    );
                }
                Err(e) => {
                    warn!(error = %e, "webhook notification failed, payment still valid");
                }
            }
        }
    }
}
