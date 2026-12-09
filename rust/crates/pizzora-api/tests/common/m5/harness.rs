//! Offline HTTP and service-validation harness for M5-T08.1.
//!
//! `OfflineContractServer` uses the real router, middleware, auth extractor,
//! JSON extractor, and error responses. PostgreSQL is a lazy pool and Redis is
//! replaced by the existing in-memory ephemeral cache, so no connection is
//! opened. Only validations that execute before a database query are asserted.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use chrono::DateTime;
use pizzora_api::error::ApiErrorEnvelope;
use pizzora_api::listener::HttpValidationListener;
use pizzora_api::router::build_router;
use pizzora_api::state::AppState;
use pizzora_auth::PasswordHasher;
use pizzora_config::AppConfig;
use pizzora_db::{
    connect_pg_pool_lazy, AuditContext, EphemeralCacheStore, InMemoryCacheStore, RedisStore,
};
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use super::fixtures::{IMAGE_ID, PRODUCT_ID};

pub fn offline_config() -> AppConfig {
    AppConfig::from_env_map(&HashMap::new()).expect("offline AppConfig builds cleanly")
}

/// A lazy PostgreSQL pool for validation paths that return before their first query.
/// This function never opens a connection.
pub fn lazy_pool() -> PgPool {
    let config = offline_config();
    connect_pg_pool_lazy(&config.database).expect("lazy PostgreSQL pool builds without connecting")
}

pub fn audit_context() -> AuditContext {
    AuditContext::new(None, "SYSTEM", "m5-t08-1-contract", Some("127.0.0.1"))
}

pub fn concrete_path(path: &str) -> String {
    path.replace("{id}", PRODUCT_ID)
        .replace("{imgId}", IMAGE_ID)
}

pub struct OfflineContractServer {
    addr: SocketAddr,
    client: reqwest::Client,
    task: JoinHandle<()>,
}

impl OfflineContractServer {
    pub async fn spawn() -> Self {
        let config = offline_config();
        let pool = connect_pg_pool_lazy(&config.database).expect("lazy pg pool");
        let redis_store = Arc::new(RedisStore::new("redis://127.0.0.1:0", 200));
        let cache_override: Arc<dyn EphemeralCacheStore> = Arc::new(InMemoryCacheStore::new());
        let hasher = PasswordHasher::new(4096, 1, 1, 32);

        let state = AppState::build_with_cache(
            config,
            pool,
            redis_store,
            Some(cache_override),
            Some(hasher),
            None,
            None,
        )
        .expect("AppState builds offline");

        let is_production = state.config.is_production();
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ephemeral loopback port");
        let addr = listener.local_addr().expect("local_addr");
        let validated_listener = HttpValidationListener::new(listener, is_production);
        let app = build_router(state).into_make_service_with_connect_info::<SocketAddr>();
        let task = tokio::spawn(async move {
            let _ = axum::serve(validated_listener.into_serve_listener(), app).await;
        });

        Self {
            addr,
            client: reqwest::Client::new(),
            task,
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, concrete_path(path))
    }

    pub fn request(&self, method: &str, path: &str) -> RequestBuilder {
        let method = Method::from_bytes(method.as_bytes()).expect("valid HTTP method fixture");
        self.client.request(method, self.url(path))
    }

    pub async fn send_empty(&self, method: &str, path: &str) -> Response {
        self.request(method, path)
            .send()
            .await
            .unwrap_or_else(|err| panic!("{method} {path} failed to reach offline server: {err}"))
    }
}

impl Drop for OfflineContractServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Assert the shared error envelope and return it for route-specific details.
pub async fn assert_error_response(
    response: Response,
    expected_status: StatusCode,
    expected_code: &str,
) -> ApiErrorEnvelope {
    let actual_status = response.status();
    let request_id = response
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = response.bytes().await.expect("read error response body");
    let envelope: ApiErrorEnvelope = serde_json::from_slice(&body).unwrap_or_else(|err| {
        panic!(
            "expected {expected_status} {expected_code} JSON error envelope, got {actual_status} \
             with body {} (parse error: {err})",
            String::from_utf8_lossy(&body)
        )
    });

    assert_eq!(
        actual_status,
        expected_status,
        "unexpected status for {expected_code}: {}",
        String::from_utf8_lossy(&body)
    );
    assert_eq!(
        envelope.error.code,
        expected_code,
        "unexpected error code: {}",
        String::from_utf8_lossy(&body)
    );
    assert!(
        !envelope.correlation_id.is_empty(),
        "error envelope must include correlation_id"
    );
    DateTime::parse_from_rfc3339(&envelope.timestamp)
        .expect("error envelope timestamp must be RFC3339");
    if let Some(request_id) = request_id {
        assert_eq!(
            request_id, envelope.correlation_id,
            "x-request-id must match the error envelope correlation_id"
        );
    }
    envelope
}
