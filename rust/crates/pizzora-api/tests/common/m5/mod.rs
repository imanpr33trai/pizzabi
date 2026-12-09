//! M5-T08.1 deterministic commerce contract baseline.
//!
//! This module contains only hermetic fixtures, route-contract metadata, and an
//! offline HTTP harness. It never connects to PostgreSQL, Redis, Razorpay, or
//! object storage. Live database tests remain in the existing `pg18_*` suites.

pub mod contract;
pub mod fixtures;
pub mod harness;
