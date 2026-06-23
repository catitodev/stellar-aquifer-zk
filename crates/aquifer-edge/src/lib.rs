pub mod sensor;
pub mod prover;
pub mod uploader;

use serde::{Deserialize, Serialize};

/// Leitura de sensor de qualidade da água
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorReading {
    pub turbidity: f64,
    pub ph: f64,
    pub temperature: f64,
    pub dissolved_oxygen: f64,
    pub timestamp_ms: u64,
}

/// Pacote de leituras pronto para gerar prova ZK
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingBatch {
    pub producer_id: String,
    pub readings: Vec<SensorReading>,
    pub threshold: u64,
}

impl ReadingBatch {
    /// Verifica se o batch está pronto (30 leituras)
    pub fn is_ready(&self) -> bool {
        self.readings.len() >= 30
    }

    /// Extrai turbidez como array de u64 para o circuito ZK
    pub fn turbidity_values(&self) -> Vec<u64> {
        self.readings
            .iter()
            .map(|r| r.turbidity as u64)
            .collect()
    }
}
