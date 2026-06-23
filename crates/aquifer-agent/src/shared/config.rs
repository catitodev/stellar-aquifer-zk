use crate::shared::error::AgentError;

/// Configuração do agente VADO
#[derive(Debug, Clone)]
pub struct VadoConfig {
    pub poll_interval_secs: u64,
    pub edge_endpoint: String,
    pub retry_max: u32,
    pub retry_base_delay_ms: u64,
    pub stellar_rpc_url: String,
    pub verifier_contract_id: String,
}

/// Configuração do agente RIVUS
#[derive(Debug, Clone)]
pub struct RivusConfig {
    pub webhook_url: String,
    pub webhook_secret: String,
    pub payment_amount_usdc: f64,
    pub stellar_rpc_url: String,
    pub facilitator_address: String,
}

/// Configuração do agente KARST
#[derive(Debug, Clone)]
pub struct KarstConfig {
    pub webhook_url: String,
    pub zscore_threshold: f64,
    pub history_window: usize,
    pub flatline_hours: u64,
    pub tamper_repeat_count: usize,
}

impl VadoConfig {
    pub fn from_env() -> Result<Self, AgentError> {
        Ok(Self {
            poll_interval_secs: parse_env("VADO_POLL_INTERVAL_SECS", 5)?,
            edge_endpoint: require_env("VADO_EDGE_ENDPOINT")?,
            retry_max: parse_env("VADO_RETRY_MAX", 3)?,
            retry_base_delay_ms: parse_env("VADO_RETRY_BASE_DELAY_MS", 500)?,
            stellar_rpc_url: require_env_or("STELLAR_RPC_URL", "https://soroban-testnet.stellar.org"),
            verifier_contract_id: require_env("VERIFIER_CONTRACT_ID")?,
        })
    }
}

impl RivusConfig {
    pub fn from_env() -> Result<Self, AgentError> {
        Ok(Self {
            webhook_url: require_env("RIVUS_WEBHOOK_URL")?,
            webhook_secret: require_env("RIVUS_WEBHOOK_SECRET")?,
            payment_amount_usdc: parse_env("RIVUS_PAYMENT_AMOUNT_USDC", 5.0)?,
            stellar_rpc_url: require_env_or("STELLAR_RPC_URL", "https://soroban-testnet.stellar.org"),
            facilitator_address: require_env("FACILITATOR_ADDRESS")?,
        })
    }
}

impl KarstConfig {
    pub fn from_env() -> Result<Self, AgentError> {
        Ok(Self {
            webhook_url: require_env("KARST_WEBHOOK_URL")?,
            zscore_threshold: parse_env("KARST_ZSCORE_THRESHOLD", 3.0)?,
            history_window: parse_env("KARST_HISTORY_WINDOW", 168)?,
            flatline_hours: parse_env("KARST_FLATLINE_HOURS", 24)?,
            tamper_repeat_count: parse_env("KARST_TAMPER_REPEAT_COUNT", 5)?,
        })
    }
}

fn require_env(key: &str) -> Result<String, AgentError> {
    std::env::var(key).map_err(|_| AgentError::Config(format!("{} not set", key)))
}

fn require_env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn parse_env<T: std::str::FromStr>(key: &str, default: T) -> Result<T, AgentError>
where
    T::Err: std::fmt::Display,
{
    match std::env::var(key) {
        Ok(val) => val
            .parse()
            .map_err(|e| AgentError::Config(format!("{}: {}", key, e))),
        Err(_) => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_karst_config_defaults() {
        std::env::set_var("KARST_WEBHOOK_URL", "https://test.com/hook");
        let config = KarstConfig::from_env().unwrap();
        assert_eq!(config.zscore_threshold, 3.0);
        assert_eq!(config.history_window, 168);
        assert_eq!(config.flatline_hours, 24);
        assert_eq!(config.tamper_repeat_count, 5);
        std::env::remove_var("KARST_WEBHOOK_URL");
    }
}
