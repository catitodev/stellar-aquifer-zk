pub mod error;
pub mod facilitator;
pub mod mpp;
pub mod server;

use serde::{Deserialize, Serialize};

/// Configuração do facilitator x402
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacilitatorConfig {
    pub stellar_rpc_url: String,
    pub facilitator_address: String,
    pub usdc_asset_code: String,
    pub usdc_issuer: String,
    pub payment_amount_stroops: i64,
    pub mpp_batch_size: usize,
    pub mpp_timeout_secs: u64,
    pub rate_limit_rpm: u32,
    pub cors_allowed_origins: Vec<String>,
    pub server_port: u16,
}

impl FacilitatorConfig {
    /// Carrega config de variáveis de ambiente
    pub fn from_env() -> Result<Self, error::X402Error> {
        Ok(Self {
            stellar_rpc_url: std::env::var("STELLAR_RPC_URL")
                .unwrap_or_else(|_| "https://soroban-testnet.stellar.org".to_string()),
            facilitator_address: std::env::var("FACILITATOR_ADDRESS")
                .map_err(|_| error::X402Error::Config("FACILITATOR_ADDRESS not set".into()))?,
            usdc_asset_code: std::env::var("USDC_ASSET_CODE")
                .unwrap_or_else(|_| "USDC".to_string()),
            usdc_issuer: std::env::var("USDC_ISSUER")
                .unwrap_or_else(|_| "GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5".to_string()),
            payment_amount_stroops: std::env::var("X402_PAYMENT_AMOUNT_STROOPS")
                .unwrap_or_else(|_| "1000000".to_string())
                .parse()
                .unwrap_or(1_000_000),
            mpp_batch_size: std::env::var("X402_MPP_BATCH_SIZE")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
            mpp_timeout_secs: std::env::var("X402_MPP_TIMEOUT_SECS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
            rate_limit_rpm: std::env::var("X402_RATE_LIMIT_RPM")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .unwrap_or(100),
            cors_allowed_origins: std::env::var("X402_CORS_ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:5173".to_string())
                .split(',')
                .map(|s| s.trim().to_string())
                .collect(),
            server_port: std::env::var("X402_SERVER_PORT")
                .unwrap_or_else(|_| "3001".to_string())
                .parse()
                .unwrap_or(3001),
        })
    }
}

/// Resposta 402 Payment Required
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRequired {
    pub version: String,
    pub accepts: Vec<PaymentAccept>,
}

/// Opção de pagamento aceita pelo facilitator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentAccept {
    pub scheme: String,
    pub network: String,
    pub asset: String,
    pub max_amount_required: String,
    pub facilitator_address: String,
}

/// Registro de pagamento verificado
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRecord {
    pub payer: String,
    pub amount_stroops: i64,
    pub tx_hash: String,
    pub verified_at: chrono::DateTime<chrono::Utc>,
}

impl PaymentRequired {
    /// Constrói resposta 402 a partir da configuração
    pub fn from_config(config: &FacilitatorConfig) -> Self {
        Self {
            version: "1.0".to_string(),
            accepts: vec![PaymentAccept {
                scheme: "stellar".to_string(),
                network: "testnet".to_string(),
                asset: format!("{}:{}", config.usdc_asset_code, config.usdc_issuer),
                max_amount_required: config.payment_amount_stroops.to_string(),
                facilitator_address: config.facilitator_address.clone(),
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_required_from_config() {
        let config = FacilitatorConfig {
            stellar_rpc_url: "https://test.stellar.org".to_string(),
            facilitator_address: "GABCDEFG".to_string(),
            usdc_asset_code: "USDC".to_string(),
            usdc_issuer: "GBBD47IF".to_string(),
            payment_amount_stroops: 1_000_000,
            mpp_batch_size: 10,
            mpp_timeout_secs: 30,
            rate_limit_rpm: 100,
            cors_allowed_origins: vec!["http://localhost:5173".to_string()],
            server_port: 3001,
        };

        let pr = PaymentRequired::from_config(&config);
        assert_eq!(pr.version, "1.0");
        assert_eq!(pr.accepts.len(), 1);
        assert_eq!(pr.accepts[0].facilitator_address, "GABCDEFG");
        assert_eq!(pr.accepts[0].max_amount_required, "1000000");
    }
}
