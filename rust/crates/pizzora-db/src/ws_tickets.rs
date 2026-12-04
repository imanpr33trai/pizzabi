use chrono::{Duration, Utc};
use pizzora_core::UserRole;
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

use crate::error::DbError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsTicketPrincipal {
    pub user_id: Uuid,
    pub session_id: Uuid,
    pub role: UserRole,
}

/// M4.7: PostgreSQL is the authoritative store for WebSocket tickets.
///
/// Ticket state (existence, expiration, one-time consumption) and every
/// security-relevant join (session ownership, session revocation, user
/// activity) live in `ws_tickets`/`user_sessions`/`users`. A process-local or
/// ephemeral cache is deliberately NOT consulted for ticket state: caches can
/// lose data (fail-open availability drift) or resurrect consumed tickets
/// after a snapshot restore (replay). Consumption is a single atomic
/// `UPDATE ... WHERE consumed_at IS NULL AND expires_at > NOW()` guarded by
/// the session/user joins, so exactly one concurrent consumer can win on any
/// instance.
#[derive(Clone)]
pub struct WsTicketRepository {
    pool: PgPool,
    ttl_seconds: i64,
}

impl WsTicketRepository {
    pub fn new(pool: PgPool, ttl_seconds: i64) -> Self {
        Self {
            pool,
            ttl_seconds: ttl_seconds.max(1),
        }
    }

    pub fn ttl_seconds(&self) -> i64 {
        self.ttl_seconds
    }

    /// Persists only the SHA-256 hash of the ticket; the raw ticket material
    /// is returned to the client exactly once by the service layer and is
    /// never stored.
    pub async fn store_hashed_ticket(
        &self,
        ticket_hash: &str,
        principal: &WsTicketPrincipal,
    ) -> Result<(), DbError> {
        let expires_at = Utc::now() + Duration::seconds(self.ttl_seconds);
        sqlx::query(
            r#"
            INSERT INTO ws_tickets (ticket_hash, user_id, role_code, session_id, expires_at)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(ticket_hash)
        .bind(principal.user_id)
        .bind(user_role_as_str(principal.role))
        .bind(principal.session_id)
        .bind(expires_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Atomically consumes a ticket. The conditional `UPDATE` is the single
    /// serialization point: concurrent consumers (same or different
    /// instances) race on `consumed_at IS NULL`, so exactly one wins. The
    /// statement fails closed when the ticket is unknown, already consumed,
    /// expired, bound to a revoked session, bound to a session owned by a
    /// different user, or bound to a deactivated user.
    pub async fn consume_hashed_ticket(
        &self,
        ticket_hash: &str,
    ) -> Result<Option<WsTicketPrincipal>, DbError> {
        if ticket_hash.is_empty() {
            return Ok(None);
        }

        let row = sqlx::query(
            r#"
            UPDATE ws_tickets t
            SET consumed_at = NOW()
            FROM user_sessions s, users u
            WHERE t.ticket_hash = $1
              AND t.consumed_at IS NULL
              AND t.expires_at > NOW()
              AND s.id = t.session_id
              AND s.user_id = t.user_id
              AND s.revoked_at IS NULL
              AND u.id = t.user_id
              AND u.is_active = TRUE
            RETURNING t.user_id, t.session_id, t.role_code
            "#,
        )
        .bind(ticket_hash)
        .fetch_optional(&self.pool)
        .await?;

        let Some(r) = row else {
            return Ok(None);
        };
        let role_raw: String = r.try_get("role_code")?;
        let Some(role) = parse_user_role(&role_raw) else {
            return Ok(None);
        };

        Ok(Some(WsTicketPrincipal {
            user_id: r.try_get("user_id")?,
            session_id: r.try_get("session_id")?,
            role,
        }))
    }
}

pub const fn user_role_as_str(role: UserRole) -> &'static str {
    match role {
        UserRole::Customer => "CUSTOMER",
        UserRole::KitchenStaff => "KITCHEN_STAFF",
        UserRole::Owner => "OWNER",
    }
}

pub fn parse_user_role(raw: &str) -> Option<UserRole> {
    match raw {
        "CUSTOMER" => Some(UserRole::Customer),
        "KITCHEN_STAFF" => Some(UserRole::KitchenStaff),
        "OWNER" => Some(UserRole::Owner),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lazy_pool() -> PgPool {
        // connect_lazy never opens a socket; safe for exercising pure logic.
        PgPool::connect_lazy("postgresql://pizzora_it_lazy:unused@127.0.0.1:1/lazy")
            .expect("lazy pool")
    }

    #[tokio::test]
    async fn ttl_is_clamped_to_at_least_one_second() {
        let pool = lazy_pool();
        assert_eq!(WsTicketRepository::new(pool.clone(), 30).ttl_seconds(), 30);
        assert_eq!(WsTicketRepository::new(pool.clone(), 0).ttl_seconds(), 1);
        assert_eq!(WsTicketRepository::new(pool.clone(), -5).ttl_seconds(), 1);
    }

    #[tokio::test]
    async fn empty_ticket_hash_is_rejected_without_a_database_round_trip() {
        let pool = lazy_pool();
        let repo = WsTicketRepository::new(pool, 30);
        let consumed = repo.consume_hashed_ticket("").await;
        assert!(matches!(consumed, Ok(None)));
    }

    #[test]
    fn role_round_trip_covers_all_seeded_roles_only() {
        for role in [UserRole::Customer, UserRole::KitchenStaff, UserRole::Owner] {
            assert_eq!(parse_user_role(user_role_as_str(role)), Some(role));
        }
        assert_eq!(parse_user_role("SUPERADMIN"), None);
        assert_eq!(parse_user_role("owner"), None);
        assert_eq!(parse_user_role(""), None);
    }
}
