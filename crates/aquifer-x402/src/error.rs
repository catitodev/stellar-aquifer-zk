/// Erros do facilitator x402
#[derive(Debug, thiserror::Error)]
pub enum X402Error {
    #[error("payment header missing")]
    PaymentHeaderMissing,

    #[error("payment header malformed: {0}")]
    PaymentHeaderMalformed(String),

    #[error("payment insufficient: required {required}, received {received}")]
    PaymentInsufficient { required: i64, received: i64 },

    #[error("payment verification failed: {0}")]
    VerificationFailed(String),

    #[error("stellar rpc error: {0}")]
    StellarRpc(String),

    #[error("session not found: {0}")]
    SessionNotFound(String),

    #[error("session expired")]
    SessionExpired,

    #[error("rate limit exceeded")]
    RateLimitExceeded,

    #[error("configuration error: {0}")]
    Config(String),
}
