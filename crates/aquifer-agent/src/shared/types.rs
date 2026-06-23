use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Prova ZK recebida de um dispositivo edge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZkProof {
    pub id: Uuid,
    pub producer: String,
    pub proof_bytes: Vec<u8>,
    pub public_inputs: Vec<u8>,
    pub submitted_at: DateTime<Utc>,
}

/// Trigger de pagamento enviado de VADO → RIVUS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentTrigger {
    pub producer: String,
    pub amount_usdc: f64,
    pub proof_id: Uuid,
    pub triggered_at: DateTime<Utc>,
}

/// Leitura de qualidade da água enviada para KARST
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterReading {
    pub producer: String,
    pub turbidity: f64,
    pub ph: f64,
    pub temperature: f64,
    pub dissolved_oxygen: f64,
    pub timestamp: DateTime<Utc>,
}

/// Resultado da verificação por VADO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub proof_id: Uuid,
    pub producer: String,
    pub valid: bool,
    pub verified_at: DateTime<Utc>,
    pub latency_ms: u64,
}

/// Anomalia detectada pelo KARST
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyAlert {
    pub producer: String,
    pub anomaly_type: AnomalyType,
    pub zscore: f64,
    pub detected_at: DateTime<Utc>,
    pub reading: WaterReading,
}

/// Tipos de anomalia detectáveis
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AnomalyType {
    /// Z-score acima do threshold
    Outlier,
    /// Leituras idênticas repetidas (sensor travado)
    SensorTamper,
    /// Salto impossível (> 5 desvios padrão)
    ImpossibleJump,
    /// Sem variação por > 24h
    Flatline,
}

impl PaymentTrigger {
    pub fn new(producer: String, amount_usdc: f64, proof_id: Uuid) -> Self {
        Self {
            producer,
            amount_usdc,
            proof_id,
            triggered_at: Utc::now(),
        }
    }
}

impl WaterReading {
    /// Retorna a turbidez como valor principal para análise de compliance
    pub fn primary_value(&self) -> f64 {
        self.turbidity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_trigger_creation() {
        let trigger = PaymentTrigger::new(
            "GPRODUCER".to_string(),
            5.0,
            Uuid::new_v4(),
        );
        assert_eq!(trigger.producer, "GPRODUCER");
        assert_eq!(trigger.amount_usdc, 5.0);
    }

    #[test]
    fn test_water_reading_primary_value() {
        let reading = WaterReading {
            producer: "GTEST".to_string(),
            turbidity: 8.5,
            ph: 7.0,
            temperature: 22.0,
            dissolved_oxygen: 6.5,
            timestamp: Utc::now(),
        };
        assert_eq!(reading.primary_value(), 8.5);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let alert = AnomalyAlert {
            producer: "GTEST".to_string(),
            anomaly_type: AnomalyType::Outlier,
            zscore: 4.2,
            detected_at: Utc::now(),
            reading: WaterReading {
                producer: "GTEST".to_string(),
                turbidity: 50.0,
                ph: 3.0,
                temperature: 40.0,
                dissolved_oxygen: 1.0,
                timestamp: Utc::now(),
            },
        };

        let json = serde_json::to_string(&alert).unwrap();
        let deserialized: AnomalyAlert = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.anomaly_type, AnomalyType::Outlier);
        assert_eq!(deserialized.zscore, 4.2);
    }
}
