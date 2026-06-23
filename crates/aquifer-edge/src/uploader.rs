use aquifer_zk::ComplianceProof;
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum UploadError {
    #[error("http error: {0}")]
    Http(String),
    #[error("serialization error: {0}")]
    Serialization(String),
    #[error("endpoint rejected proof: {0}")]
    Rejected(String),
}

/// Payload enviado para o endpoint VADO
#[derive(Debug, Serialize)]
pub struct ProofUpload {
    pub producer: String,
    pub proof_bytes: String,       // hex-encoded
    pub public_inputs: String,     // hex-encoded
    pub compliance_hash: String,   // hex-encoded
}

impl ProofUpload {
    pub fn from_proof(producer: &str, proof: &ComplianceProof) -> Self {
        Self {
            producer: producer.to_string(),
            proof_bytes: hex::encode(&proof.proof_bytes),
            public_inputs: hex::encode(&proof.public_inputs),
            compliance_hash: hex::encode(proof.compliance_hash),
        }
    }
}

/// Envia prova para o endpoint VADO (feature native apenas)
#[cfg(feature = "native")]
pub async fn upload_proof(
    endpoint: &str,
    producer: &str,
    proof: &ComplianceProof,
) -> Result<(), UploadError> {
    let payload = ProofUpload::from_proof(producer, proof);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| UploadError::Http(e.to_string()))?;

    let response = client
        .post(endpoint)
        .json(&payload)
        .send()
        .await
        .map_err(|e| UploadError::Http(e.to_string()))?;

    if !response.status().is_success() {
        return Err(UploadError::Rejected(format!(
            "status {}",
            response.status()
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proof_upload_serialization() {
        let proof = ComplianceProof {
            proof_bytes: vec![0xAB; 64],
            compliance_hash: [0x01; 32],
            public_inputs: vec![0xCD; 40],
        };

        let upload = ProofUpload::from_proof("GTEST_PRODUCER", &proof);
        assert_eq!(upload.producer, "GTEST_PRODUCER");
        assert!(!upload.proof_bytes.is_empty());
        assert!(!upload.compliance_hash.is_empty());
    }
}
