/// Erros comuns dos agentes AQUIFER
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("http request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("json serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("stellar rpc error: {0}")]
    StellarRpc(String),

    #[error("proof verification failed: {0}")]
    VerificationFailed(String),

    #[error("channel send failed: {0}")]
    ChannelSend(String),

    #[error("channel receive failed")]
    ChannelRecv,

    #[error("webhook delivery failed: {0}")]
    WebhookFailed(String),

    #[error("timeout after {0}ms")]
    Timeout(u64),
}
