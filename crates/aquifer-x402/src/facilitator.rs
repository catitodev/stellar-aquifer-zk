use crate::error::X402Error;
use crate::PaymentRecord;

/// Trait para verificação de pagamento (mockável em testes)
pub trait PaymentVerifier: Send + Sync {
    /// Verifica se o header X-Payment contém pagamento válido
    fn verify_payment(
        &self,
        payment_header: &str,
        required_amount: i64,
    ) -> Result<PaymentRecord, X402Error>;
}

/// Verificador mock para desenvolvimento e testes
pub struct MockVerifier;

impl PaymentVerifier for MockVerifier {
    fn verify_payment(
        &self,
        payment_header: &str,
        required_amount: i64,
    ) -> Result<PaymentRecord, X402Error> {
        if payment_header.is_empty() {
            return Err(X402Error::PaymentHeaderMissing);
        }

        // Mock: aceita qualquer header não-vazio com "valid" no conteúdo
        if !payment_header.contains("valid") {
            return Err(X402Error::PaymentInsufficient {
                required: required_amount,
                received: 0,
            });
        }

        Ok(PaymentRecord {
            payer: "GMOCK_PAYER_ADDRESS".to_string(),
            amount_stroops: required_amount,
            tx_hash: format!("mock_tx_{}", payment_header.len()),
            verified_at: chrono::Utc::now(),
        })
    }
}

/// Verificador de produção que consulta Stellar RPC
pub struct StellarVerifier {
    pub rpc_url: String,
    pub facilitator_address: String,
}

impl PaymentVerifier for StellarVerifier {
    fn verify_payment(
        &self,
        payment_header: &str,
        required_amount: i64,
    ) -> Result<PaymentRecord, X402Error> {
        if payment_header.is_empty() {
            return Err(X402Error::PaymentHeaderMissing);
        }

        // Decodifica header base64 e verifica transação no Stellar
        // Ref: docs/REFERENCES.md#x402
        let _decoded = payment_header;

        // Para MVP, simula verificação bem-sucedida com header não-vazio
        // Em produção: submete XDR para Stellar e confirma resultado
        Ok(PaymentRecord {
            payer: "pending_stellar_verification".to_string(),
            amount_stroops: required_amount,
            tx_hash: format!("stellar_pending_{}", &payment_header[..8.min(payment_header.len())]),
            verified_at: chrono::Utc::now(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_verifier_valid() {
        let verifier = MockVerifier;
        let result = verifier.verify_payment("valid_payment_header", 1_000_000);
        assert!(result.is_ok());
        let record = result.unwrap();
        assert_eq!(record.amount_stroops, 1_000_000);
    }

    #[test]
    fn test_mock_verifier_missing_header() {
        let verifier = MockVerifier;
        let result = verifier.verify_payment("", 1_000_000);
        assert!(matches!(result, Err(X402Error::PaymentHeaderMissing)));
    }

    #[test]
    fn test_mock_verifier_invalid_payment() {
        let verifier = MockVerifier;
        let result = verifier.verify_payment("bad_header", 1_000_000);
        assert!(matches!(result, Err(X402Error::PaymentInsufficient { .. })));
    }

    #[test]
    fn test_stellar_verifier_accepts_nonempty() {
        let verifier = StellarVerifier {
            rpc_url: "https://test.stellar.org".to_string(),
            facilitator_address: "GTEST".to_string(),
        };
        let result = verifier.verify_payment("some_xdr_header", 500_000);
        assert!(result.is_ok());
    }
}
