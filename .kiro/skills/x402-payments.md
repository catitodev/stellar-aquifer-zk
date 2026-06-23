# Skill: x402 Micropayments

## When to use
Implementing payment flow in `crates/aquifer-x402/`

## Protocol flow
```
Client                    Facilitator              Stellar
  │                           │                       │
  ├──GET /api/data──────────►│                       │
  │                           │ (no payment header)   │
  │◄──402 {                  │                       │
  │    amount: "1000000",    │                       │
  │    asset: "USDC:issuer", │                       │
  │    network: "stellar",   │                       │
  │    facilitator: "G..."   │                       │
  │  }────────────────────────┤                       │
  │                           │                       │
  ├──GET /api/data──────────►│                       │
  │  X-Payment: <base64 tx>  ├──verify on Stellar───►│
  │                           │◄──confirmed───────────┤
  │◄──200 {data}─────────────┤                       │
```

## Key patterns

### Servidor (axum)
```rust
async fn payment_middleware(
    State(config): State<Arc<FacilitatorConfig>>,
    headers: HeaderMap,
    req: Request,
    next: Next,
) -> Response {
    match headers.get("X-Payment") {
        None => payment_required_response(&config),
        Some(header) => {
            match verify_payment(header, &config).await {
                Ok(_) => next.run(req).await,
                Err(_) => payment_required_response(&config),
            }
        }
    }
}
```

### MPP Session batching
```rust
pub struct MppSession {
    pub producer: String,
    pub payments: Vec<PaymentRecord>,
    pub created_at: DateTime<Utc>,
    pub settled: bool,
}

impl MppSession {
    pub fn should_settle(&self, batch_size: usize, timeout_secs: u64) -> bool {
        self.payments.len() >= batch_size
            || self.created_at.elapsed_secs() >= timeout_secs
    }
}
```

### Resposta 402
```rust
#[derive(Serialize)]
pub struct PaymentRequired {
    pub version: &'static str,
    pub accepts: Vec<PaymentAccept>,
}

#[derive(Serialize)]
pub struct PaymentAccept {
    pub scheme: &'static str,
    pub network: &'static str,
    pub asset: String,
    pub max_amount_required: String,
    pub facilitator_address: String,
}
```

## References
- x402 spec: https://github.com/coinbase/x402
- Stellar x402: https://github.com/stellar/x402-stellar
- Ref: docs/REFERENCES.md#x402
