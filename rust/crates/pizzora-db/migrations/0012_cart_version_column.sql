-- UD-11 (Option B, owner-authorized 2026-12-14): additive cart version column.
-- Forward-only; existing migrations remain immutable. Rollback evidence is the
-- documented manual script `ALTER TABLE carts DROP COLUMN version;` (never
-- auto-executed; see docs/reviews/UD11_IMPLEMENTATION_PLAN.md §3.1).
ALTER TABLE carts ADD COLUMN version BIGINT NOT NULL DEFAULT 0;
