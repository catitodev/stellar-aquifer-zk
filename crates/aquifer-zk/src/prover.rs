use crate::{ComplianceError, ComplianceInput, ComplianceProof};

/// Interface para geração de provas ZK
///
/// Em produção, usa bb.js (WASM) ou Barretenberg nativo.
/// Em testes, pode ser mockado.
pub trait ProofGenerator: Send + Sync {
    /// Gera prova ZK para o input de compliance
    fn generate_proof(&self, input: &ComplianceInput) -> Result<ComplianceProof, ComplianceError>;

    /// Verifica prova localmente (sem enviar para Soroban)
    fn verify_proof(&self, proof: &ComplianceProof) -> Result<bool, ComplianceError>;
}

/// Implementação stub para desenvolvimento e testes locais.
/// Simula geração de prova sem executar o circuito Noir.
pub struct MockProver;

impl ProofGenerator for MockProver {
    fn generate_proof(&self, input: &ComplianceInput) -> Result<ComplianceProof, ComplianceError> {
        let avg = input.validate()?;

        // Simula hash de compliance (sha256 simplificado para testes)
        let hash_input = format!("{}{}", avg, input.threshold);
        let mut compliance_hash = [0u8; 32];
        for (i, byte) in hash_input.as_bytes().iter().enumerate() {
            if i >= 32 {
                break;
            }
            compliance_hash[i] = *byte;
        }

        // Simula bytes de prova (32 bytes fixos para mock)
        let proof_bytes = vec![0xAB; 64];

        // Simula public inputs
        let public_inputs = [
            input.threshold.to_be_bytes().to_vec(),
            compliance_hash.to_vec(),
        ]
        .concat();

        Ok(ComplianceProof {
            proof_bytes,
            compliance_hash,
            public_inputs,
        })
    }

    fn verify_proof(&self, proof: &ComplianceProof) -> Result<bool, ComplianceError> {
        // Mock: verifica que proof não está vazia e hash não é zero
        if proof.proof_bytes.is_empty() {
            return Ok(false);
        }
        if proof.compliance_hash == [0u8; 32] {
            return Ok(false);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_prover_generates_valid_proof() {
        let prover = MockProver;
        let input = ComplianceInput {
            readings: [10; 30],
            threshold: 15,
        };
        let proof = prover.generate_proof(&input).unwrap();
        assert!(!proof.proof_bytes.is_empty());
        assert_ne!(proof.compliance_hash, [0u8; 32]);
        assert!(!proof.public_inputs.is_empty());
    }

    #[test]
    fn test_mock_prover_rejects_invalid_input() {
        let prover = MockProver;
        let input = ComplianceInput {
            readings: [50; 30],
            threshold: 10,
        };
        let result = prover.generate_proof(&input);
        assert!(result.is_err());
    }

    #[test]
    fn test_mock_prover_verifies_proof() {
        let prover = MockProver;
        let input = ComplianceInput {
            readings: [8; 30],
            threshold: 20,
        };
        let proof = prover.generate_proof(&input).unwrap();
        assert!(prover.verify_proof(&proof).unwrap());
    }

    #[test]
    fn test_mock_prover_rejects_empty_proof() {
        let prover = MockProver;
        let empty_proof = ComplianceProof {
            proof_bytes: vec![],
            compliance_hash: [0u8; 32],
            public_inputs: vec![],
        };
        assert!(!prover.verify_proof(&empty_proof).unwrap());
    }
}
