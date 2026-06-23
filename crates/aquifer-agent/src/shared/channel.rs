use tokio::sync::mpsc;

use crate::shared::types::{PaymentTrigger, WaterReading, ZkProof};

/// Canais de comunicação entre agentes
pub struct AgentChannels {
    /// Edge → VADO: provas ZK pendentes de verificação
    pub proof_tx: mpsc::Sender<ZkProof>,
    pub proof_rx: mpsc::Receiver<ZkProof>,

    /// VADO → RIVUS: triggers de pagamento
    pub payment_tx: mpsc::Sender<PaymentTrigger>,
    pub payment_rx: mpsc::Receiver<PaymentTrigger>,

    /// VADO → KARST: leituras para análise de anomalia
    pub reading_tx: mpsc::Sender<WaterReading>,
    pub reading_rx: mpsc::Receiver<WaterReading>,
}

impl AgentChannels {
    /// Cria canais com capacidade configurável
    pub fn new(capacity: usize) -> Self {
        let (proof_tx, proof_rx) = mpsc::channel(capacity);
        let (payment_tx, payment_rx) = mpsc::channel(capacity);
        let (reading_tx, reading_rx) = mpsc::channel(capacity);

        Self {
            proof_tx,
            proof_rx,
            payment_tx,
            payment_rx,
            reading_tx,
            reading_rx,
        }
    }

    /// Capacidade padrão (256 mensagens)
    pub fn default_capacity() -> Self {
        Self::new(256)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_proof_channel() {
        let mut channels = AgentChannels::new(10);
        let proof = ZkProof {
            id: Uuid::new_v4(),
            producer: "GTEST".to_string(),
            proof_bytes: vec![0xAB; 64],
            public_inputs: vec![1; 32],
            submitted_at: Utc::now(),
        };

        channels.proof_tx.send(proof.clone()).await.unwrap();
        let received = channels.proof_rx.try_recv().unwrap();
        assert_eq!(received.producer, "GTEST");
    }

    #[tokio::test]
    async fn test_payment_channel() {
        let mut channels = AgentChannels::new(10);
        let trigger = PaymentTrigger::new("GPRODUCER".to_string(), 5.0, Uuid::new_v4());

        channels.payment_tx.send(trigger).await.unwrap();
        let received = channels.payment_rx.try_recv().unwrap();
        assert_eq!(received.producer, "GPRODUCER");
    }
}
