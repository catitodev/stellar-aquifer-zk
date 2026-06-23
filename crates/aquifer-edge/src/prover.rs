use aquifer_zk::{ComplianceError, ComplianceInput, ComplianceProof};
use aquifer_zk::prover::{MockProver, ProofGenerator};
use crate::ReadingBatch;

/// Gera prova ZK a partir de um batch de leituras
pub fn generate_proof_from_batch(batch: &ReadingBatch) -> Result<ComplianceProof, ComplianceError> {
    if !batch.is_ready() {
        return Err(ComplianceError::ProofGenerationFailed(
            format!("batch needs 30 readings, has {}", batch.readings.len()),
        ));
    }

    let turbidity_values = batch.turbidity_values();
    let mut readings = [0u64; 30];
    for (i, val) in turbidity_values.iter().take(30).enumerate() {
        readings[i] = *val;
    }

    let input = ComplianceInput {
        readings,
        threshold: batch.threshold,
    };

    // Valida localmente antes de gerar prova
    input.validate()?;

    // Gera prova via MockProver (substituir por Barretenberg em produção)
    let prover = MockProver;
    prover.generate_proof(&input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SensorReading;

    fn make_batch(turbidity: f64, threshold: u64) -> ReadingBatch {
        let readings: Vec<SensorReading> = (0..30)
            .map(|_| SensorReading {
                turbidity,
                ph: 7.0,
                temperature: 20.0,
                dissolved_oxygen: 7.0,
                timestamp_ms: 0,
            })
            .collect();

        ReadingBatch {
            producer_id: "GTEST".to_string(),
            readings,
            threshold,
        }
    }

    #[test]
    fn test_generate_proof_valid() {
        let batch = make_batch(8.0, 15);
        let proof = generate_proof_from_batch(&batch);
        assert!(proof.is_ok());
    }

    #[test]
    fn test_generate_proof_non_compliant() {
        let batch = make_batch(50.0, 10);
        let proof = generate_proof_from_batch(&batch);
        assert!(proof.is_err());
    }

    #[test]
    fn test_generate_proof_insufficient_readings() {
        let batch = ReadingBatch {
            producer_id: "GTEST".to_string(),
            readings: vec![],
            threshold: 15,
        };
        let proof = generate_proof_from_batch(&batch);
        assert!(proof.is_err());
    }
}
