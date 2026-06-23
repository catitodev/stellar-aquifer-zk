use proptest::prelude::*;
use aquifer_zk::ComplianceInput;
use aquifer_zk::prover::{MockProver, ProofGenerator};

proptest! {
    /// Invariante: se avg >= 2 e avg <= threshold, prova SEMPRE gera com sucesso
    #[test]
    fn prop_valid_inputs_always_produce_proof(
        threshold in 10u64..1000,
        reading_value in 2u64..100,
    ) {
        // Garante que reading_value <= threshold
        let capped = reading_value.min(threshold);
        let input = ComplianceInput {
            readings: [capped; 30],
            threshold,
        };

        let prover = MockProver;
        let result = prover.generate_proof(&input);
        prop_assert!(result.is_ok(), "Prova deveria gerar para avg={} threshold={}", capped, threshold);
    }

    /// Invariante: se avg > threshold, prova SEMPRE falha
    #[test]
    fn prop_exceeding_threshold_always_fails(
        threshold in 2u64..50,
        excess in 1u64..100,
    ) {
        let reading_value = threshold + excess;
        let input = ComplianceInput {
            readings: [reading_value; 30],
            threshold,
        };

        let prover = MockProver;
        let result = prover.generate_proof(&input);
        prop_assert!(result.is_err(), "Prova deveria falhar para avg={} threshold={}", reading_value, threshold);
    }

    /// Invariante: se avg < 2 (sanity check), prova SEMPRE falha
    #[test]
    fn prop_below_sanity_always_fails(
        threshold in 100u64..1000,
    ) {
        let input = ComplianceInput {
            readings: [1; 30],
            threshold,
        };

        let prover = MockProver;
        let result = prover.generate_proof(&input);
        prop_assert!(result.is_err(), "Prova deveria falhar para avg=1 (sanity check)");
    }

    /// Invariante: provas geradas com sucesso SEMPRE verificam como válidas
    #[test]
    fn prop_generated_proofs_always_verify(
        threshold in 10u64..500,
        reading_value in 2u64..100,
    ) {
        let capped = reading_value.min(threshold);
        let input = ComplianceInput {
            readings: [capped; 30],
            threshold,
        };

        let prover = MockProver;
        if let Ok(proof) = prover.generate_proof(&input) {
            let valid = prover.verify_proof(&proof).unwrap();
            prop_assert!(valid, "Prova gerada deveria verificar como válida");
        }
    }

    /// Invariante: average() é sempre determinístico
    #[test]
    fn prop_average_is_deterministic(
        readings in prop::array::uniform30(0u64..1000),
    ) {
        let input = ComplianceInput {
            readings,
            threshold: 100,
        };
        let avg1 = input.average();
        let avg2 = input.average();
        prop_assert_eq!(avg1, avg2);
    }
}
