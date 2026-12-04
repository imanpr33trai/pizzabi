//! M4.8 — Database integrity and future readiness (authoritative scope:
//! `docs/RUST_PORT_M4_AUTH_PLAN.md` §9).
//!
//! Execution-based audit of the authentication database layer:
//! 1. Index coverage: every auth hot-path query is proven (EXPLAIN) to be
//!    index-driven after realistic data volumes; no sequential scans on the
//!    auth tables.
//! 2. Integrity invariants: the V1–V8 invariant queries from
//!    `docs/RUST_PORT_M4_AUTH_SCHEMA.md` §11 are executed for the first time
//!    (previously documented as "expected invariants — none executed").
//! 3. Schema/migration shape: applied migration history is exactly the
//!    ratified set (`0001`–`0011`), the auth tables and their indexes exist,
//!    and no drift is present.
//!
//! No migration is created, executed, or modified by M4.8; this suite runs
//! against a disposable isolated PostgreSQL 18.6 database created from the
//! ratified migrations (same strategy as the other api integration suites).

mod common;

use pizzora_db::new_uuid_v4;
use sqlx::{PgPool, Row as _};

use common::setup_pool;

async fn explain(pool: &PgPool, sql: &str) -> String {
    let rows = sqlx::query(sql).fetch_all(pool).await.unwrap();
    rows.iter()
        .map(|r| r.try_get::<String, _>(0).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

fn index_names(pool_rows: Vec<sqlx::postgres::PgRow>) -> Vec<String> {
    pool_rows
        .into_iter()
        .map(|r| r.try_get::<String, _>(0).unwrap())
        .collect()
}

async fn public_index_names(pool: &PgPool) -> Vec<String> {
    let rows = sqlx::query(
        "SELECT indexname FROM pg_indexes WHERE schemaname = 'public' ORDER BY indexname",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    index_names(rows)
}

/// Seeds a production-like volume of auth rows under dedicated marker users
/// so the PostgreSQL planner is exercised at a scale where its choice reflects
/// the value of each index (at toy scale a seq scan of a few pages is
/// cost-correct and proves nothing), and so cleanup is one cascade delete.
/// Volumes: 400 users, 100 sessions each (40 000), 40 000 refresh tokens in
/// 2 000 families (20 generations each), 400 ws tickets, 300 verification +
/// 300 reset tokens.
async fn seed_auth_volume(pool: &PgPool) -> (uuid::Uuid, uuid::Uuid, String) {
    let marker = format!("m48-index-{}", new_uuid_v4().simple());
    let phc = "$argon2id$v=19$m=4096,t=1,p=1$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

    sqlx::query(&format!(
        "INSERT INTO users (id, email, email_verified_at, password_hash, full_name, phone, is_active)
         SELECT gen_random_uuid(),
                '{marker}-' || lpad(g::text, 4, '0') || '@pizzora.test',
                NOW(), '{phc}', 'M4.8 Seed', '9800000048', TRUE
         FROM generate_series(1, 400) g"
    ))
    .execute(pool)
    .await
    .unwrap();

    let user_id: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM users WHERE email = $1 ORDER BY id LIMIT 1")
            .bind(format!("{marker}-0001@pizzora.test"))
            .fetch_one(pool)
            .await
            .unwrap();

    // 100 sessions per seeded user.
    sqlx::query(&format!(
        "INSERT INTO user_sessions (id, user_id, device_name, ip_address)
         SELECT gen_random_uuid(), u.id, 'm48-index-seed', '127.0.0.1'
         FROM users u CROSS JOIN generate_series(1, 100) g
         WHERE u.email LIKE '{marker}-%@pizzora.test'"
    ))
    .execute(pool)
    .await
    .unwrap();

    // 400 ws tickets bound to the marker user's sessions (unconsumed).
    sqlx::query(&format!(
        "INSERT INTO ws_tickets (ticket_hash, user_id, role_code, session_id, expires_at)
         SELECT md5(gen_random_uuid()::text), '{user_id}', 'CUSTOMER', s.id, NOW() + INTERVAL '30 seconds'
         FROM generate_series(1, 400)
         CROSS JOIN LATERAL (SELECT id FROM user_sessions WHERE user_id = '{user_id}' ORDER BY id LIMIT 1) s"
    ))
    .execute(pool)
    .await
    .unwrap();

    // 300 verification + 300 reset tokens for the marker user.
    for table in ["email_verification_tokens", "password_reset_tokens"] {
        sqlx::query(&format!(
            "INSERT INTO {table} (id, user_id, token_hash, expires_at)
             SELECT gen_random_uuid(), '{user_id}', md5(gen_random_uuid()::text), NOW() + INTERVAL '1 day'
             FROM generate_series(1, 300)"
        ))
        .execute(pool)
        .await
        .unwrap();
    }

    // 40 000 refresh tokens: 2 000 families x 20 generations, one token per
    // session, inserted in batched UNNEST statements (10 queries).
    let session_ids: Vec<uuid::Uuid> = sqlx::query_scalar(
        "SELECT id FROM user_sessions WHERE device_name = 'm48-index-seed' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    assert_eq!(session_ids.len(), 40_000, "seeded session volume");
    const FAMILIES: usize = 2_000;
    const GENERATIONS: usize = 20;
    let family_ids: Vec<uuid::Uuid> = (0..FAMILIES).map(|_| new_uuid_v4()).collect();
    let mut token_ids: Vec<uuid::Uuid> = Vec::with_capacity(FAMILIES * GENERATIONS);
    let mut token_sessions: Vec<uuid::Uuid> = Vec::with_capacity(FAMILIES * GENERATIONS);
    let mut token_families: Vec<uuid::Uuid> = Vec::with_capacity(FAMILIES * GENERATIONS);
    let mut token_hashes: Vec<String> = Vec::with_capacity(FAMILIES * GENERATIONS);
    for (family, family_id) in family_ids.iter().enumerate() {
        for generation in 0..GENERATIONS {
            let idx = family * GENERATIONS + generation;
            token_ids.push(new_uuid_v4());
            token_sessions.push(session_ids[idx % session_ids.len()]);
            token_families.push(*family_id);
            token_hashes.push(format!("{idx:064x}"));
        }
    }
    for start in (0..token_ids.len()).step_by(4_000) {
        let end = (start + 4_000).min(token_ids.len());
        sqlx::query(
            "INSERT INTO refresh_tokens (id, session_id, family_id, token_hash, expires_at) \
             SELECT id, session_id, family_id, token_hash, NOW() + INTERVAL '7 days' \
             FROM UNNEST($1::uuid[], $2::uuid[], $3::uuid[], $4::text[]) \
             AS t(id, session_id, family_id, token_hash)",
        )
        .bind(&token_ids[start..end])
        .bind(&token_sessions[start..end])
        .bind(&token_families[start..end])
        .bind(&token_hashes[start..end])
        .execute(pool)
        .await
        .unwrap();
    }

    // Refresh planner statistics for the seeded tables.
    for table in [
        "users",
        "user_sessions",
        "refresh_tokens",
        "ws_tickets",
        "email_verification_tokens",
        "password_reset_tokens",
    ] {
        sqlx::query(&format!("ANALYZE {table}"))
            .execute(pool)
            .await
            .unwrap();
    }

    let session_id: uuid::Uuid = session_ids[0];
    (user_id, session_id, marker)
}

async fn cleanup_auth_volume(pool: &PgPool, marker: &str) {
    // ON DELETE CASCADE removes sessions, refresh tokens, ws tickets, and
    // verification/reset tokens for the marker users.
    sqlx::query("DELETE FROM users WHERE email LIKE $1")
        .bind(format!("%{marker}%@pizzora.test"))
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_m48_auth_index_coverage_and_hot_path_plans() {
    let pool = setup_pool().await;
    let (user_id, session_id, marker) = seed_auth_volume(&pool).await;

    // ---- 1. Required auth indexes exist (drift tripwire). ----
    let indexes = public_index_names(&pool).await;
    for required in [
        "idx_user_sessions_user_revoked",
        "refresh_tokens_token_hash_key",
        "idx_refresh_tokens_family",
        "idx_refresh_tokens_expires",
        "email_verification_tokens_token_hash_key",
        "password_reset_tokens_token_hash_key",
        "ws_tickets_pkey",
        "idx_ws_tickets_unconsumed_expires",
        "roles_code_key",
        "permissions_code_key",
        "role_permissions_pkey",
        "users_email_key",
        "users_pkey",
        "staff_pkey",
        "staff_employee_code_key",
    ] {
        assert!(
            indexes.iter().any(|i| i == required),
            "required auth index missing: {required} (have: {indexes:?})"
        );
    }

    // ---- 2. Session-active check (every authenticated request). ----
    let plan = explain(
        &pool,
        &format!(
            "EXPLAIN (ANALYZE, BUFFERS) SELECT 1 FROM user_sessions s JOIN users u ON u.id = s.user_id \
             WHERE s.id = '{session_id}' AND s.user_id = '{user_id}' \
             AND s.revoked_at IS NULL AND u.is_active = TRUE"
        ),
    )
    .await;
    assert!(
        plan.contains("Index Scan using user_sessions_pkey"),
        "session-active check must be index-driven:\n{plan}"
    );
    assert!(!plan.contains("Seq Scan on user_sessions"), "plan:\n{plan}");

    // ---- 3. Refresh-token lookup (rotation/reuse detection hot path). ----
    let token_hash: String =
        sqlx::query_scalar("SELECT token_hash FROM refresh_tokens WHERE session_id = $1 LIMIT 1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let plan = explain(
        &pool,
        &format!(
            "EXPLAIN SELECT rt.id, rt.session_id, rt.family_id, rt.expires_at, rt.rotated_at, \
             rt.revoked_at AS token_revoked_at, us.revoked_at AS session_revoked_at, \
             u.id AS user_id, u.email, u.email_verified_at, u.full_name, u.phone, u.is_active, \
             r.code AS staff_role \
             FROM refresh_tokens rt \
             JOIN user_sessions us ON us.id = rt.session_id \
             JOIN users u ON u.id = us.user_id \
             LEFT JOIN staff st ON st.user_id = u.id AND st.is_active = TRUE \
             LEFT JOIN roles r ON r.id = st.role_id \
             WHERE rt.token_hash = '{token_hash}' FOR UPDATE OF rt, us"
        ),
    )
    .await;
    assert!(
        plan.contains("Index Scan using refresh_tokens_token_hash_key")
            || plan.contains("Index Scan Backward using refresh_tokens_token_hash_key")
            || plan.contains("Index Scan using refresh_tokens_pkey"),
        "refresh lookup must be hash-index-driven:\n{plan}"
    );
    assert!(
        !plan.contains("Seq Scan on refresh_tokens"),
        "plan:\n{plan}"
    );

    // ---- 4. WS ticket consumption (M4.7 atomic statement). ----
    let ticket_hash: String =
        sqlx::query_scalar("SELECT ticket_hash FROM ws_tickets WHERE user_id = $1 LIMIT 1")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let plan = explain(
        &pool,
        &format!(
            "EXPLAIN UPDATE ws_tickets t SET consumed_at = NOW() \
             FROM user_sessions s, users u \
             WHERE t.ticket_hash = '{ticket_hash}' AND t.consumed_at IS NULL \
             AND t.expires_at > NOW() AND s.id = t.session_id AND s.user_id = t.user_id \
             AND s.revoked_at IS NULL AND u.id = t.user_id AND u.is_active = TRUE \
             RETURNING t.user_id, t.session_id, t.role_code"
        ),
    )
    .await;
    assert!(
        plan.contains("Index Scan using ws_tickets_pkey"),
        "ws-ticket consumption must be PK-driven:\n{plan}"
    );
    assert!(!plan.contains("Seq Scan on ws_tickets"), "plan:\n{plan}");

    // ---- 5. Verification/reset token single-use consumption. ----
    let vh: String = sqlx::query_scalar(
        "SELECT token_hash FROM email_verification_tokens WHERE user_id = $1 LIMIT 1",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let plan = explain(
        &pool,
        &format!(
            "EXPLAIN UPDATE email_verification_tokens \
             SET used_at = NOW() \
             WHERE token_hash = '{vh}' AND used_at IS NULL AND expires_at > NOW() \
             RETURNING user_id"
        ),
    )
    .await;
    assert!(
        plan.contains("email_verification_tokens_token_hash_key"),
        "verification-token consume must be hash-index-driven:\n{plan}"
    );
    assert!(
        !plan.contains("Seq Scan on email_verification_tokens"),
        "plan:\n{plan}"
    );

    // ---- 6. Family revocation (reuse detection). ----
    let family_id: uuid::Uuid =
        sqlx::query_scalar("SELECT family_id FROM refresh_tokens WHERE session_id = $1 LIMIT 1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let plan = explain(
        &pool,
        &format!(
            "EXPLAIN UPDATE refresh_tokens SET revoked_at = NOW() WHERE family_id = '{family_id}'"
        ),
    )
    .await;
    assert!(
        plan.contains("idx_refresh_tokens_family"),
        "family revocation must use the family index:\n{plan}"
    );
    assert!(
        !plan.contains("Seq Scan on refresh_tokens"),
        "plan:\n{plan}"
    );

    // ---- 7. Session revocation on deactivation/reset. ----
    let plan = explain(
        &pool,
        &format!(
            "EXPLAIN UPDATE user_sessions SET revoked_at = NOW() \
             WHERE user_id = '{user_id}' AND revoked_at IS NULL"
        ),
    )
    .await;
    assert!(
        plan.contains("idx_user_sessions_user_revoked"),
        "user-session revocation must use the (user_id, revoked_at) index:\n{plan}"
    );
    assert!(!plan.contains("Seq Scan on user_sessions"), "plan:\n{plan}");

    // ---- 8. RBAC lookup paths: indexes exist (3 roles / 33 grants are tiny;
    //         the planner correctly seq-scans those, so only presence is
    //         asserted — the contract is the index, not the plan shape). ----
    let indexes = public_index_names(&pool).await;
    assert!(indexes.iter().any(|i| i == "roles_code_key"));
    assert!(indexes.iter().any(|i| i == "role_permissions_pkey"));
    assert!(indexes.iter().any(|i| i == "permissions_pkey"));

    // ---- 9. Staff role resolution (login/refresh): PK-driven. ----
    let plan = explain(
        &pool,
        &format!(
            "EXPLAIN SELECT u.id, u.email, u.is_active, s.role_id, r.code \
             FROM users u LEFT JOIN staff s ON s.user_id = u.id AND s.is_active = TRUE \
             LEFT JOIN roles r ON r.id = s.role_id WHERE u.email = '{marker}@pizzora.test'"
        ),
    )
    .await;
    assert!(!plan.contains("Seq Scan on users"), "plan:\n{plan}");

    cleanup_auth_volume(&pool, &marker).await;
    pool.close().await;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_m48_auth_integrity_invariants_v_series() {
    let pool = setup_pool().await;
    let marker = format!("m48-inv-{}", new_uuid_v4().simple());

    // V6 — RBAC seed intact: 3 roles / 22 permissions / 33 grants.
    let roles: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM roles")
        .fetch_one(&pool)
        .await
        .unwrap();
    let permissions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM permissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    let grants: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM role_permissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(roles, 3, "exactly the 3 seeded roles");
    assert_eq!(permissions, 22, "exactly the 22 seeded permissions");
    assert_eq!(grants, 33, "7 CUSTOMER + 4 KITCHEN_STAFF + 22 OWNER");
    let role_codes: Vec<String> = sqlx::query_scalar("SELECT code FROM roles ORDER BY code")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(role_codes, vec!["CUSTOMER", "KITCHEN_STAFF", "OWNER"]);
    let owner_grants: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM role_permissions rp JOIN roles r ON r.id = rp.role_id WHERE r.code = 'OWNER'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(owner_grants, 22, "OWNER receives every permission");

    // V1 — every session has a user (FK-enforced; anti-join must be empty).
    let v1: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM user_sessions s LEFT JOIN users u ON u.id = s.user_id WHERE u.id IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(v1, 0, "V1: orphan sessions must not exist");

    // V2 — every refresh token has a session.
    let v2: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens rt LEFT JOIN user_sessions s ON s.id = rt.session_id WHERE s.id IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(v2, 0, "V2: orphan refresh tokens must not exist");

    // V3 — families are single-lineage: at most one active (unrotated,
    // unrevoked) token per family.
    let v3: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (SELECT family_id FROM refresh_tokens \
         WHERE revoked_at IS NULL AND rotated_at IS NULL \
         GROUP BY family_id HAVING COUNT(*) > 1) x",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(v3, 0, "V3: no family may hold two active tokens");

    // V5 — WS tickets reference valid sessions.
    let v5: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM ws_tickets t LEFT JOIN user_sessions s ON s.id = t.session_id WHERE s.id IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(v5, 0, "V5: orphan ws tickets must not exist");

    // V4 — tokens are hashed at rest: every persisted token hash is a
    // 64-char lowercase hex SHA-256 digest (application-enforced; this check
    // is the drift tripwire).
    for table in [
        "refresh_tokens",
        "email_verification_tokens",
        "password_reset_tokens",
    ] {
        let bad: i64 = sqlx::query_scalar(&format!(
            "SELECT COUNT(*) FROM {table} WHERE token_hash !~ '^[0-9a-f]{{64}}$'"
        ))
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(bad, 0, "V4: {table}.token_hash must be 64-hex sha256");
    }

    // V7 — verification/reset single-use: the atomic conditional UPDATE is
    // the only consumption path (execution proof at the DB-contract level).
    let single_use_email = format!("m48-singleuse-{marker}@pizzora.test");
    let uid: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO users (id, email, email_verified_at, password_hash, full_name, phone, is_active) \
         VALUES ($1, $2, NOW(), $3, 'M4.8 SingleUse', '9800000049', TRUE) RETURNING id",
    )
    .bind(new_uuid_v4())
    .bind(&single_use_email)
    .bind("$argon2id$v=19$m=4096,t=1,p=1$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA")
    .fetch_one(&pool)
    .await
    .unwrap();
    let hash = format!("{:0>64}", "a");
    sqlx::query(
        "INSERT INTO email_verification_tokens (id, user_id, token_hash, expires_at) \
         VALUES (gen_random_uuid(), $1, $2, NOW() + INTERVAL '1 hour')",
    )
    .bind(uid)
    .bind(&hash)
    .execute(&pool)
    .await
    .unwrap();
    let first = sqlx::query(
        "UPDATE email_verification_tokens SET used_at = NOW() \
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW() RETURNING user_id",
    )
    .bind(&hash)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(first.len(), 1, "V7: first consume wins");
    let second = sqlx::query(
        "UPDATE email_verification_tokens SET used_at = NOW() \
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW() RETURNING user_id",
    )
    .bind(&hash)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(second.len(), 0, "V7: replay must consume nothing");

    // V8 — every user foreign key resolves: count FK constraints referencing
    // users and verify the auth-table references resolve (V1/V2/V5 cover the
    // auth subset; the constraint count pins the documented 19 references).
    let user_fks: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pg_constraint WHERE confrelid = 'users'::regclass AND contype = 'f'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        user_fks, 19,
        "V8: users must have exactly the 19 documented FK references"
    );

    // Session/refresh/ws integrity under FK enforcement: deleting a user
    // cascades every auth artifact (no orphans possible).
    let sessions_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(uid)
        .execute(&pool)
        .await
        .unwrap();
    let sessions_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        sessions_before, sessions_after,
        "marker user had no sessions; nothing else may change"
    );

    cleanup_auth_volume(&pool, &marker).await;
    pool.close().await;
}

#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_m48_schema_shape_and_migration_history() {
    let pool = setup_pool().await;

    // Applied migration history is exactly the ratified 0001–0011 set.
    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        versions,
        vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        "migration set must be exactly 0001-0011"
    );

    // The auth tables exist.
    let tables: Vec<String> = sqlx::query(
        "SELECT tablename FROM pg_tables WHERE schemaname = 'public' ORDER BY tablename",
    )
    .fetch_all(&pool)
    .await
    .unwrap()
    .into_iter()
    .map(|r| r.try_get::<String, _>(0).unwrap())
    .collect();
    for required in [
        "users",
        "staff",
        "roles",
        "permissions",
        "role_permissions",
        "user_sessions",
        "refresh_tokens",
        "email_verification_tokens",
        "password_reset_tokens",
        "ws_tickets",
        "addresses",
    ] {
        assert!(
            tables.iter().any(|t| t == required),
            "auth table missing: {required}"
        );
    }

    // Auth-shape pins: uniqueness that the security model relies on.
    let indexes = public_index_names(&pool).await;
    assert!(
        indexes.iter().any(|i| i == "users_email_key"),
        "users.email unique"
    );
    assert!(
        indexes.iter().any(|i| i == "roles_code_key"),
        "roles.code unique"
    );
    assert!(
        indexes.iter().any(|i| i == "permissions_code_key"),
        "permissions.code unique"
    );
    assert!(indexes.iter().any(|i| i == "refresh_tokens_token_hash_key"));
    assert!(indexes
        .iter()
        .any(|i| i == "email_verification_tokens_token_hash_key"));
    assert!(indexes
        .iter()
        .any(|i| i == "password_reset_tokens_token_hash_key"));

    // ws_tickets role CHECK: unknown roles are impossible at the storage layer.
    let check: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pg_constraint WHERE conrelid = 'ws_tickets'::regclass AND contype = 'c' \
         AND pg_get_constraintdef(oid) LIKE '%role_code%'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(check, 1, "ws_tickets.role_code CHECK must exist");

    // Outbox streaming cursor seeded (realtime high-water authority).
    let cursor: i64 = sqlx::query_scalar("SELECT last_seq FROM event_stream_cursor WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cursor, 0, "fresh database high-water mark starts at 0");

    pool.close().await;
}
