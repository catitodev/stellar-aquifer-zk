use crate::shared::error::AgentError;

/// Cliente para interação com Stellar Soroban RPC
#[derive(Debug, Clone)]
pub struct StellarClient {
    rpc_url: String,
    http_client: reqwest::Client,
}

impl StellarClient {
    pub fn new(rpc_url: &str) -> Self {
        Self {
            rpc_url: rpc_url.to_string(),
            http_client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("failed to build HTTP client"),
        }
    }

    /// Invoca contrato Soroban para verificação de prova
    pub async fn invoke_verify(
        &self,
        contract_id: &str,
        producer: &str,
        proof: &[u8],
        public_inputs: &[u8],
    ) -> Result<bool, AgentError> {
        // Constrói payload JSON-RPC para simulateTransaction
        let payload = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "simulateTransaction",
            "params": {
                "transaction": {
                    "contractId": contract_id,
                    "function": "verify",
                    "args": {
                        "producer": producer,
                        "proof": hex::encode(proof),
                        "public_inputs": hex::encode(public_inputs),
                    }
                }
            }
        });

        let response = self
            .http_client
            .post(&self.rpc_url)
            .json(&payload)
            .send()
            .await
            .map_err(AgentError::Http)?;

        if !response.status().is_success() {
            return Err(AgentError::StellarRpc(format!(
                "RPC returned {}",
                response.status()
            )));
        }

        // Parse response
        let body: serde_json::Value = response.json().await.map_err(AgentError::Http)?;

        // Extrai resultado (simplificado para MVP)
        let result = body["result"]["returnValue"]
            .as_bool()
            .unwrap_or(false);

        Ok(result)
    }

    /// Health check do nó Stellar
    pub async fn health_check(&self) -> Result<bool, AgentError> {
        let payload = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getHealth"
        });

        let response = self
            .http_client
            .post(&self.rpc_url)
            .json(&payload)
            .send()
            .await
            .map_err(AgentError::Http)?;

        Ok(response.status().is_success())
    }

    pub fn rpc_url(&self) -> &str {
        &self.rpc_url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stellar_client_creation() {
        let client = StellarClient::new("https://soroban-testnet.stellar.org");
        assert_eq!(client.rpc_url(), "https://soroban-testnet.stellar.org");
    }
}
