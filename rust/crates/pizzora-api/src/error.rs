use std::collections::BTreeMap;

use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{SecondsFormat, Utc};
use pizzora_auth::AuthError;
use pizzora_config::ConfigError;
use pizzora_core::DomainError;
use pizzora_db::{new_uuid_v4, DbError};
use pizzora_payments::PaymentError;
use serde::{Deserialize, Serialize};
use tracing::error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiErrorDetail {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub details: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiErrorEnvelope {
    pub error: ApiErrorDetail,
    pub correlation_id: String,
    pub timestamp: String,
}

/// UD-10/UD-11: a fresh payload embedded beside the error envelope on
/// conflict responses (boxed variants keep the enum small).
#[derive(Debug, Clone)]
pub enum StalePayload {
    /// `409 QUOTE_STALE` renders this under a top-level `quote` key.
    Quote(Box<crate::dto::PricingQuoteResponse>),
    /// `409 CART_VERSION_CONFLICT` renders this under a top-level `cart` key.
    Cart(Box<crate::dto::CartResponseDto>),
}

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
    pub details: BTreeMap<String, String>,
    pub retry_after_secs: Option<u64>,
    /// Boxed to keep `ApiError` small (clippy `result_large_err`); envelope
    /// behavior is unchanged.
    pub correlation_id: Option<Box<str>>,
    /// UD-10/UD-11: the fresh payload embedded beside the envelope on the
    /// 409 stale/conflict bodies, if any.
    pub stale_payload: Option<Box<StalePayload>>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
            details: BTreeMap::new(),
            retry_after_secs: None,
            correlation_id: None,
            stale_payload: None,
        }
    }

    pub fn with_stale_quote(mut self, quote: crate::dto::PricingQuoteResponse) -> Self {
        self.stale_payload = Some(Box::new(StalePayload::Quote(Box::new(quote))));
        self
    }

    pub fn with_stale_cart(mut self, cart: crate::dto::CartResponseDto) -> Self {
        self.stale_payload = Some(Box::new(StalePayload::Cart(Box::new(cart))));
        self
    }

    pub fn with_details(mut self, details: BTreeMap<String, String>) -> Self {
        self.details = details;
        self
    }

    pub fn with_detail(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.insert(key.into(), value.into());
        self
    }

    pub fn with_retry_after(mut self, secs: u64) -> Self {
        self.retry_after_secs = Some(secs);
        self
    }

    pub fn with_correlation_id(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(Box::from(correlation_id.into()));
        self
    }

    pub fn validation(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    pub fn unauthorized(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, code, message)
    }

    pub fn forbidden(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, code, message)
    }

    pub fn not_found(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, code, message)
    }

    pub fn conflict(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, code, message)
    }

    pub fn unprocessable(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, message)
    }

    pub fn rate_limited(message: impl Into<String>, retry_after_secs: u64) -> Self {
        Self::new(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", message)
            .with_retry_after(retry_after_secs)
    }

    pub fn service_unavailable(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::SERVICE_UNAVAILABLE, code, message)
    }

    pub fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            "An unexpected server error occurred.",
        )
    }

    pub fn to_envelope(&self, correlation_id: &str) -> ApiErrorEnvelope {
        ApiErrorEnvelope {
            error: ApiErrorDetail {
                code: self.code.clone(),
                message: self.message.clone(),
                details: self.details.clone(),
            },
            correlation_id: correlation_id.to_owned(),
            timestamp: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        }
    }

    pub fn into_response_with_correlation(self, correlation_id: &str) -> Response {
        let envelope = self.to_envelope(correlation_id);

        // UD-10/UD-11: an embedded fresh payload (quote or cart) is rendered
        // beside the standard error envelope under its own top-level key.
        let embedded = self.stale_payload.and_then(|payload| match *payload {
            StalePayload::Quote(quote) => serde_json::to_value(&quote).ok().map(|q| (q, "quote")),
            StalePayload::Cart(cart) => serde_json::to_value(&cart).ok().map(|c| (c, "cart")),
        });

        let mut resp = match embedded {
            Some((payload, key)) => {
                let mut value = match serde_json::to_value(&envelope) {
                    Ok(v) => v,
                    Err(_) => return ApiError::internal().into_response(),
                };
                value[key] = payload;
                (self.status, Json(value)).into_response()
            }
            None => (self.status, Json(envelope)).into_response(),
        };
        if let Ok(cid_val) = HeaderValue::from_str(correlation_id) {
            resp.headers_mut()
                .insert(HeaderName::from_static("x-request-id"), cid_val);
        }
        if let Some(secs) = self.retry_after_secs {
            if let Ok(val) = HeaderValue::from_str(&secs.to_string()) {
                resp.headers_mut().insert(header::RETRY_AFTER, val);
            }
        }
        resp
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let resolved_cid = self
            .correlation_id
            .as_ref()
            .map(|s| s.to_string())
            .or_else(crate::middleware::current_request_correlation_id)
            .unwrap_or_else(|| new_uuid_v4().to_string());
        self.into_response_with_correlation(&resolved_cid)
    }
}

impl From<DomainError> for ApiError {
    fn from(value: DomainError) -> Self {
        match value {
            DomainError::Validation { code, message } => Self::validation(code, message),
            DomainError::Unprocessable { code, message } => Self::unprocessable(code, message),
            DomainError::Conflict { code, message } => Self::conflict(code, message),
            DomainError::InvalidObjectKey(message) => {
                Self::validation("INVALID_OBJECT_KEY", message)
            }
            DomainError::CheeseUnavailable { code, message }
            | DomainError::SauceUnavailable { code, message }
            | DomainError::StandardToppingUnavailable { code, message }
            | DomainError::HalfAndHalfUnavailable { code, message } => {
                Self::validation(code, message)
            }
            other => Self::validation("VALIDATION_ERROR", other.to_string()),
        }
    }
}

impl From<DbError> for ApiError {
    fn from(value: DbError) -> Self {
        match value {
            DbError::Validation { code, message } => Self::validation(code, message),
            DbError::Unauthorized { code, message } => Self::unauthorized(code, message),
            DbError::Forbidden { code, message } => Self::forbidden(code, message),
            DbError::NotFound { code, message } => Self::not_found(code, message),
            DbError::Conflict { code, message } => Self::conflict(code, message),
            DbError::Unprocessable { code, message } => Self::unprocessable(code, message),
            DbError::Domain(domain) => Self::from(domain),
            other => {
                error!(error = %other, "Unhandled database layer error");
                Self::internal()
            }
        }
    }
}

impl From<AuthError> for ApiError {
    fn from(value: AuthError) -> Self {
        match value {
            AuthError::Validation { code, message } => Self::validation(code, message),
            AuthError::Unauthorized { code, message } => Self::unauthorized(code, message),
            AuthError::Forbidden { code, message } => Self::forbidden(code, message),
            AuthError::Conflict { code, message } => Self::conflict(code, message),
            AuthError::NotFound { code, message } => Self::not_found(code, message),
            AuthError::Db(db) => Self::from(db),
            other => {
                error!(error = %other, "Unhandled auth layer error");
                Self::internal()
            }
        }
    }
}

impl From<PaymentError> for ApiError {
    fn from(value: PaymentError) -> Self {
        match value {
            PaymentError::Validation { code, message } => Self::validation(code, message),
            PaymentError::Unauthorized { code, message } => Self::unauthorized(code, message),
            PaymentError::Forbidden { code, message } => Self::forbidden(code, message),
            PaymentError::NotFound { code, message } => Self::not_found(code, message),
            PaymentError::Conflict { code, message } => Self::conflict(code, message),
            PaymentError::Unprocessable { code, message } => Self::unprocessable(code, message),
            PaymentError::Db(db) => Self::from(db),
            PaymentError::Domain(domain) => Self::from(domain),
            PaymentError::Gateway(gw) => {
                error!(gateway_code = %gw.code, "Payment gateway failure");
                Self::new(
                    StatusCode::BAD_GATEWAY,
                    "GATEWAY_ERROR",
                    "Payment gateway communication failed.",
                )
            }
            other => {
                error!(error = %other, "Unhandled payment layer error");
                Self::internal()
            }
        }
    }
}

impl From<pizzora_payments::RazorpayGatewayError> for ApiError {
    fn from(value: pizzora_payments::RazorpayGatewayError) -> Self {
        Self::from(PaymentError::Gateway(value))
    }
}

impl From<ConfigError> for ApiError {
    fn from(value: ConfigError) -> Self {
        error!(error = %value, "Configuration error surfaced during request");
        Self::internal()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(value: sqlx::Error) -> Self {
        error!(error = %value, "Unhandled SQLx error");
        Self::internal()
    }
}

pub fn now_iso8601() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn format_iso8601(dt: chrono::DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Millis, true)
}
