#[path = "../shared/mod.rs"]
mod shared;

use shared::types::ZkProof;

use chrono::Utc;
use uuid::Uuid;
use tracing::info;

/// Simula coleta de leitura de sensor para desenvolvimento
fn simulate_sensor_reading() -> Vec<u8> {
    // Simula 30 leituras de turbidez como public_inputs
    let readings: Vec<u64> = (0..30).map(|i| 8 + (i % 5)).collect();
    serde_json::to_vec(&readings).unwrap_or_default()
}

/// Simula geração de prova ZK
fn simulate_proof_generation() -> Vec<u8> {
    vec![0xAB; 64] // Prova simulada de 64 bytes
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

    info!("EDGE IoT agent starting (simulation mode)");

    let proof = ZkProof {
        id: Uuid::new_v4(),
        producer: "GSIMULATED_PRODUCER_ADDRESS".to_string(),
        proof_bytes: simulate_proof_generation(),
        public_inputs: simulate_sensor_reading(),
        submitted_at: Utc::now(),
    };

    info!(proof_id = %proof.id, "generated simulated proof");

    // Em produção: envia para VADO_EDGE_ENDPOINT via HTTP POST
    println!("{}", serde_json::to_string_pretty(&proof).unwrap_or_default());
}
