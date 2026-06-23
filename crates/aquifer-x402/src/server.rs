use std::sync::Arc;
use std::net::SocketAddr;

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json},
    routing::get,
};
use tower_http::cors::{CorsLayer, Any};

use crate::{FacilitatorConfig, PaymentRequired};
use crate::facilitator::{PaymentVerifier, MockVerifier};

/// Estado compartilhado do servidor
pub struct AppState {
    pub config: FacilitatorConfig,
    pub verifier: Box<dyn PaymentVerifier>,
}

/// Constrói o router do servidor x402
pub fn build_router(config: FacilitatorConfig) -> Router {
    let state = Arc::new(AppState {
        config: config.clone(),
        verifier: Box::new(MockVerifier),
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/readings", get(handle_readings))
        .route("/health", get(handle_health))
        .layer(cors)
        .with_state(state)
}

/// Handler principal: verifica pagamento ou retorna 402
async fn handle_readings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    // Verifica header X-Payment
    let payment_header = headers
        .get("X-Payment")
        .and_then(|v| v.to_str().ok());

    match payment_header {
        None => {
            // Retorna 402 Payment Required
            let body = PaymentRequired::from_config(&state.config);
            (StatusCode::PAYMENT_REQUIRED, Json(body)).into_response()
        }
        Some(header) => {
            // Verifica pagamento
            match state.verifier.verify_payment(header, state.config.payment_amount_stroops) {
                Ok(_record) => {
                    // Pagamento válido: retorna dados
                    let response = serde_json::json!({
                        "status": "ok",
                        "data": {
                            "message": "readings data available",
                            "timestamp": chrono::Utc::now().to_rfc3339()
                        }
                    });
                    (StatusCode::OK, Json(response)).into_response()
                }
                Err(_) => {
                    // Pagamento inválido: retorna 402
                    let body = PaymentRequired::from_config(&state.config);
                    (StatusCode::PAYMENT_REQUIRED, Json(body)).into_response()
                }
            }
        }
    }
}

/// Health check endpoint
async fn handle_health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "aquifer-x402-facilitator"
    }))
}

/// Inicia o servidor (chamado pelo binário)
pub async fn run_server(config: FacilitatorConfig) -> Result<(), Box<dyn std::error::Error>> {
    let addr = SocketAddr::from(([0, 0, 0, 0], config.server_port));
    let router = build_router(config);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("x402 facilitator listening on {}", addr);
    axum::serve(listener, router).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn test_config() -> FacilitatorConfig {
        FacilitatorConfig {
            stellar_rpc_url: "https://test.stellar.org".to_string(),
            facilitator_address: "GTEST".to_string(),
            usdc_asset_code: "USDC".to_string(),
            usdc_issuer: "GBBD47IF".to_string(),
            payment_amount_stroops: 1_000_000,
            mpp_batch_size: 10,
            mpp_timeout_secs: 30,
            rate_limit_rpm: 100,
            cors_allowed_origins: vec!["http://localhost:5173".to_string()],
            server_port: 3001,
        }
    }

    #[tokio::test]
    async fn test_health_endpoint() {
        let router = build_router(test_config());
        let request = Request::builder()
            .uri("/health")
            .body(Body::empty())
            .unwrap();

        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_readings_without_payment_returns_402() {
        let router = build_router(test_config());
        let request = Request::builder()
            .uri("/api/readings")
            .body(Body::empty())
            .unwrap();

        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::PAYMENT_REQUIRED);
    }

    #[tokio::test]
    async fn test_readings_with_valid_payment_returns_200() {
        let router = build_router(test_config());
        let request = Request::builder()
            .uri("/api/readings")
            .header("X-Payment", "valid_payment_data")
            .body(Body::empty())
            .unwrap();

        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_readings_with_invalid_payment_returns_402() {
        let router = build_router(test_config());
        let request = Request::builder()
            .uri("/api/readings")
            .header("X-Payment", "bad_payment_rejected")
            .body(Body::empty())
            .unwrap();

        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::PAYMENT_REQUIRED);
    }
}
