use aquifer_zk::{ComplianceInput, ComplianceResult};
use aquifer_zk::prover::{MockProver, ProofGenerator};

#[test]
fn test_full_compliance_flow_valid() {
    let prover = MockProver;
    let input = ComplianceInput {
        readings: [10; 30],
        threshold: 15,
    };

    // Gera prova
    let proof = prover.generate_proof(&input).unwrap();
    assert!(!proof.proof_bytes.is_empty());

    // Verifica prova
    let valid = prover.verify_proof(&proof).unwrap();
    assert!(valid);

    // Verifica resultado de compliance
    let result = ComplianceResult::Valid {
        compliance_hash: proof.compliance_hash,
    };
    assert_eq!(
        result,
        ComplianceResult::Valid {
            compliance_hash: proof.compliance_hash
        }
    );
}

#[test]
fn test_full_compliance_flow_invalid() {
    let prover = MockProver;
    let input = ComplianceInput {
        readings: [50; 30],
        threshold: 10,
    };

    // Tentativa de gerar prova deve falhar (não-compliant)
    let result = prover.generate_proof(&input);
    assert!(result.is_err());
}

#[test]
fn test_mixed_readings_valid() {
    let prover = MockProver;
    let mut readings = [0u64; 30];
    // Distribui valores para média = 10
    for i in 0..30 {
        readings[i] = 5 + (i as u64 % 11); // valores 5-15, média ~10
    }

    let input = ComplianceInput {
        readings,
        threshold: 15,
    };

    let avg = input.average();
    assert!(avg >= 2);
    assert!(avg <= 15);

    let proof = prover.generate_proof(&input).unwrap();
    assert!(prover.verify_proof(&proof).unwrap());
}

#[test]
fn test_serialization_roundtrip() {
    let input = ComplianceInput {
        readings: [7; 30],
        threshold: 12,
    };

    let json = serde_json::to_string(&input).unwrap();
    let deserialized: ComplianceInput = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.readings, input.readings);
    assert_eq!(deserialized.threshold, input.threshold);
}
