//! UD-10 (Option D): stateless quote identity and stale-quote protection.
//!
//! Issues and verifies opaque, HMAC-SHA256-signed quote tokens. The token is
//! the only carrier of identity state: no quote table, no migration, no new
//! route. Binding is (user ID, persisted-cart fingerprint, canonical merged
//! item-set hash); freshness is a fixed server-owned TTL. Idempotency keys
//! remain a separate mechanism.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use chrono::{DateTime, SecondsFormat, Utc};
use hmac::{Hmac, Mac};
use pizzora_core::ParsedCartItem;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row as _};
use uuid::Uuid;

use crate::error::ApiError;

pub const QUOTE_IDENTITY_VERSION: &str = "qz1";
pub const QUOTE_IDENTITY_TTL_SECS: i64 = 900;

type HmacSha256 = Hmac<Sha256>;

/// Verification failures mapped to the 400/409 contract in the approved plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteIdentityError {
    /// Malformed, unverifiable, wrong-user, or unknown-version token.
    Invalid,
    /// Expired, cart-fingerprint-mismatched, or item-set-mismatched token.
    Stale,
}

/// Wire payload carried inside the opaque token (never trusted unverified).
#[derive(Debug, Serialize, Deserialize)]
struct QuoteTokenPayload {
    v: u32,
    sub: String,
    ph: String,
    cfp: String,
    iat: i64,
    exp: i64,
}

/// Canonical, order-insensitive item-set string for a merged cart.
///
/// This is the exact canonicalization historically embedded in checkout's
/// `compute_request_hash`: sorted per-item parts with sorted modifier ID sets
/// and `none` for absent optional IDs. Quote identity and checkout idempotency
/// share this single source of truth so the two hashes cannot drift.
pub fn canonical_item_set_string(merged: &[ParsedCartItem]) -> String {
    let sorted_ids = |ids: &[Uuid]| -> String {
        let mut values: Vec<String> = ids.iter().map(ToString::to_string).collect();
        values.sort();
        values.join(",")
    };
    let optional_id = |id: Option<Uuid>| -> String {
        id.map(|value| value.to_string())
            .unwrap_or_else(|| "none".to_owned())
    };
    let mut item_parts: Vec<String> = merged
        .iter()
        .map(|i| {
            format!(
                "{}:{}:{}:{}:{}:cheese={}:sauce={}:standard={}:hah_config={}:hah_left={}:hah_right={}",
                i.product_id,
                i.variant_id,
                i.crust_id,
                sorted_ids(&i.topping_ids),
                i.quantity,
                optional_id(i.cheese_id),
                optional_id(i.sauce_id),
                sorted_ids(&i.standard_topping_ids),
                optional_id(i.half_and_half_config_id),
                sorted_ids(&i.half_and_half_left_topping_ids),
                sorted_ids(&i.half_and_half_right_topping_ids),
            )
        })
        .collect();
    item_parts.sort();
    item_parts.join(";")
}

/// Hex SHA-256 of the canonical merged item-set string.
pub fn canonical_item_set_hash(merged: &[ParsedCartItem]) -> String {
    let canonical = canonical_item_set_string(merged);
    hex::encode(Sha256::digest(canonical.as_bytes()))
}

/// UD-11 (Option B): canonical modifier-inclusive signature for a single
/// merged cart line — the same normalization as the core merge key
/// (`ConfigKey`): configuration identity only, **excluding quantity**
/// (merge_duplicate_configurations sums quantities into one configuration).
/// The signature is stable across replaces for identical configurations even
/// though server line IDs regenerate.
pub fn canonical_line_signature(line: &ParsedCartItem) -> String {
    let sorted_ids = |ids: &[Uuid]| -> String {
        let mut values: Vec<String> = ids.iter().map(ToString::to_string).collect();
        values.sort();
        values.join(",")
    };
    let optional_id = |id: Option<Uuid>| -> String {
        id.map(|value| value.to_string())
            .unwrap_or_else(|| "none".to_owned())
    };
    let canonical = format!(
        "{}:{}:{}:toppings={}:cheese={}:sauce={}:standard={}:hah_config={}:hah_left={}:hah_right={}",
        line.product_id,
        line.variant_id,
        line.crust_id,
        sorted_ids(&line.topping_ids),
        optional_id(line.cheese_id),
        optional_id(line.sauce_id),
        sorted_ids(&line.standard_topping_ids),
        optional_id(line.half_and_half_config_id),
        sorted_ids(&line.half_and_half_left_topping_ids),
        sorted_ids(&line.half_and_half_right_topping_ids),
    );
    hex::encode(Sha256::digest(canonical.as_bytes()))
}

/// Persisted-cart fingerprint for quote binding: `<cart_id>:<updated_at
/// unix micros>`, or `none` when the user has no cart row.
pub async fn load_cart_fingerprint(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<String, ApiError> {
    let row = sqlx::query("SELECT id, updated_at FROM carts WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(conn)
        .await?;
    Ok(match row {
        Some(r) => {
            let id: Uuid = r.try_get("id")?;
            let updated_at: DateTime<Utc> = r.try_get("updated_at")?;
            format!("{id}:{}", updated_at.timestamp_micros())
        }
        None => "none".to_owned(),
    })
}

/// Issue a signed quote identity. `now_unix_secs` is injected for exact TTL
/// boundary tests; production callers pass `Utc::now().timestamp()`.
pub fn issue(
    secret: &str,
    user_id: Uuid,
    item_set_hash: &str,
    cart_fingerprint: &str,
    now_unix_secs: i64,
) -> Result<crate::dto::QuoteIdentityDto, ApiError> {
    let exp = now_unix_secs + QUOTE_IDENTITY_TTL_SECS;
    let payload = QuoteTokenPayload {
        v: 1,
        sub: user_id.to_string(),
        ph: item_set_hash.to_owned(),
        cfp: cart_fingerprint.to_owned(),
        iat: now_unix_secs,
        exp,
    };
    let payload_bytes = serde_json::to_vec(&payload).map_err(|_| ApiError::internal())?;
    let tag = sign(secret, &payload_bytes)?;
    let token = format!(
        "{}.{}.{}",
        QUOTE_IDENTITY_VERSION,
        URL_SAFE_NO_PAD.encode(&payload_bytes),
        URL_SAFE_NO_PAD.encode(tag)
    );
    Ok(crate::dto::QuoteIdentityDto {
        quote_id: token,
        payload_hash: item_set_hash.to_owned(),
        issued_at: unix_to_rfc3339(now_unix_secs)?,
        expires_at: unix_to_rfc3339(exp)?,
    })
}

/// Verify a supplied token against the current user, cart fingerprint, and
/// canonical item-set hash at `now_unix_secs`.
pub fn verify(
    token: &str,
    secret: &str,
    expected_user: Uuid,
    expected_cart_fingerprint: &str,
    expected_item_set_hash: &str,
    now_unix_secs: i64,
) -> Result<(), QuoteIdentityError> {
    let parts: Vec<&str> = token.split('.').collect();
    let [version, payload_b64, tag_b64] = parts.as_slice() else {
        return Err(QuoteIdentityError::Invalid);
    };
    if *version != QUOTE_IDENTITY_VERSION {
        return Err(QuoteIdentityError::Invalid);
    }
    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| QuoteIdentityError::Invalid)?;
    let tag = URL_SAFE_NO_PAD
        .decode(tag_b64)
        .map_err(|_| QuoteIdentityError::Invalid)?;
    verify_signature(secret, &payload_bytes, &tag)?;

    let payload: QuoteTokenPayload =
        serde_json::from_slice(&payload_bytes).map_err(|_| QuoteIdentityError::Invalid)?;
    if payload.v != 1 {
        return Err(QuoteIdentityError::Invalid);
    }
    let sub = Uuid::parse_str(&payload.sub).map_err(|_| QuoteIdentityError::Invalid)?;
    if sub != expected_user {
        return Err(QuoteIdentityError::Invalid);
    }
    if now_unix_secs >= payload.exp {
        return Err(QuoteIdentityError::Stale);
    }
    if payload.cfp != expected_cart_fingerprint {
        return Err(QuoteIdentityError::Stale);
    }
    if payload.ph != expected_item_set_hash {
        return Err(QuoteIdentityError::Stale);
    }
    Ok(())
}

fn sign(secret: &str, payload_bytes: &[u8]) -> Result<Vec<u8>, ApiError> {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| ApiError::internal())?;
    mac.update(format!("{QUOTE_IDENTITY_VERSION}.").as_bytes());
    mac.update(payload_bytes);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn verify_signature(
    secret: &str,
    payload_bytes: &[u8],
    tag: &[u8],
) -> Result<(), QuoteIdentityError> {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| QuoteIdentityError::Invalid)?;
    mac.update(format!("{QUOTE_IDENTITY_VERSION}.").as_bytes());
    mac.update(payload_bytes);
    mac.verify_slice(tag)
        .map_err(|_| QuoteIdentityError::Invalid)
}

fn unix_to_rfc3339(secs: i64) -> Result<String, ApiError> {
    DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.to_rfc3339_opts(SecondsFormat::Secs, true))
        .ok_or_else(ApiError::internal)
}
