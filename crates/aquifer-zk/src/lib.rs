pub mod prover;

use serde::{Deserialize, Serialize};

/// Leituras de sensor para gerar prova de compliance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceInput {
    /// 30 leituras de turbidez (privadas no circuito ZK)
    pub readings: [u64; 30],
    /// Threshold de compliance (público no circuito ZK)
    pub threshold: u64,
}

/// Prova ZK gerada pelo circuito aquifer_compliance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceProof {
    /// Bytes serializado da prova UltraHonk
    pub proof_bytes: Vec<u8>,
    /// Hash de compliance (output público do circuito)
    pub compliance_hash: [u8; 32],
    /// Inputs públicos serializados (threshold + hash)
    pub public_inputs: Vec<u8>,
}

/// Resultado de verificação de compliance
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ComplianceResult {
    /// Produtor está em compliance
    Valid { compliance_hash: [u8; 32] },
    /// Produtor falhou na verificação
    Invalid { reason: String },
}

impl ComplianceInput {
    /// Calcula a média das leituras
    pub fn average(&self) -> u64 {
        let sum: u64 = self.readings.iter().sum();
        sum / 30
    }

    /// Verifica se o input passaria no circuito (validação local sem ZK)
    pub fn validate(&self) -> Result<u64, ComplianceError> {
        let avg = self.average();
        if avg < 2 {
            return Err(ComplianceError::BelowSanityMinimum { avg });
        }
        if avg > self.threshold {
            return Err(ComplianceError::ExceedsThreshold {
                avg,
                threshold: self.threshold,
            });
        }
        Ok(avg)
    }
}

/// Erros de compliance
#[derive(Debug, thiserror::Error)]
pub enum ComplianceError {
    #[error("avg {avg} below sanity minimum (2)")]
    BelowSanityMinimum { avg: u64 },

    #[error("avg {avg} exceeds threshold {threshold}")]
    ExceedsThreshold { avg: u64, threshold: u64 },

    #[error("proof generation failed: {0}")]
    ProofGenerationFailed(String),

    #[error("proof verification failed: {0}")]
    VerificationFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_input_average() {
        let input = ComplianceInput {
            readings: [10; 30],
            threshold: 15,
        };
        assert_eq!(input.average(), 10);
    }

    #[test]
    fn test_validate_passes() {
        let input = ComplianceInput {
            readings: [10; 30],
            threshold: 15,
        };
        assert!(input.validate().is_ok());
        assert_eq!(input.validate().unwrap(), 10);
    }

    #[test]
    fn test_validate_exceeds_threshold() {
        let input = ComplianceInput {
            readings: [20; 30],
            threshold: 10,
        };
        assert!(matches!(
            input.validate(),
            Err(ComplianceError::ExceedsThreshold { .. })
        ));
    }

    #[test]
    fn test_validate_below_sanity() {
        let input = ComplianceInput {
            readings: [1; 30],
            threshold: 100,
        };
        assert!(matches!(
            input.validate(),
            Err(ComplianceError::BelowSanityMinimum { .. })
        ));
    }

    #[test]
    fn test_validate_boundary_exact_threshold() {
        let input = ComplianceInput {
            readings: [5; 30],
            threshold: 5,
        };
        assert!(input.validate().is_ok());
    }
}
