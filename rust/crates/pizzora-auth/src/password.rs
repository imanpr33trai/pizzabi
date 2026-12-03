use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher as _, PasswordVerifier as _, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use rand::RngCore as _;
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

use crate::error::AuthError;

pub const DEFAULT_ARGON2_MEMORY_KB: u32 = 65_536;
pub const DEFAULT_ARGON2_ITERATIONS: u32 = 3;
pub const DEFAULT_ARGON2_PARALLELISM: u32 = 1;
pub const DEFAULT_ARGON2_HASH_LEN: usize = 32;

pub struct CryptoTokens;

impl CryptoTokens {
    pub fn generate_opaque_token(num_bytes: usize) -> String {
        let len = num_bytes.max(16);
        let mut bytes = vec![0u8; len];
        OsRng.fill_bytes(&mut bytes);
        URL_SAFE_NO_PAD.encode(bytes)
    }

    pub fn sha256_hex(input: &str) -> String {
        let digest = Sha256::digest(input.as_bytes());
        hex::encode(digest)
    }

    pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
        a.len() == b.len() && bool::from(a.ct_eq(b))
    }
}

#[derive(Debug, Clone)]
pub struct PasswordHasher {
    memory_kb: u32,
    iterations: u32,
    parallelism: u32,
    hash_length_bytes: usize,
}

impl Default for PasswordHasher {
    fn default() -> Self {
        Self::new(
            DEFAULT_ARGON2_MEMORY_KB,
            DEFAULT_ARGON2_ITERATIONS,
            DEFAULT_ARGON2_PARALLELISM,
            DEFAULT_ARGON2_HASH_LEN,
        )
    }
}

impl PasswordHasher {
    pub fn new(
        memory_kb: u32,
        iterations: u32,
        parallelism: u32,
        hash_length_bytes: usize,
    ) -> Self {
        Self {
            memory_kb,
            iterations,
            parallelism,
            hash_length_bytes,
        }
    }

    pub fn hash(&self, password: &str) -> Result<String, AuthError> {
        if password.chars().count() < 8 {
            return Err(AuthError::Validation {
                code: "WEAK_PASSWORD",
                message: "Password must be at least 8 characters long.".to_owned(),
            });
        }
        let params = Params::new(
            self.memory_kb,
            self.iterations,
            self.parallelism,
            Some(self.hash_length_bytes),
        )
        .map_err(|err| AuthError::Crypto(format!("invalid Argon2 parameters: {err}")))?;

        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let salt = SaltString::generate(&mut OsRng);
        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|err| AuthError::Crypto(format!("Argon2id hashing failed: {err}")))?;
        Ok(hash.to_string())
    }

    pub fn verify(&self, password: &str, encoded_hash: &str) -> bool {
        let Ok(parsed) = PasswordHash::new(encoded_hash) else {
            return false;
        };
        if parsed.algorithm.as_str() != "argon2id" {
            return false;
        }
        // M4.2.2 resource guard: Argon2 verification allocates and computes
        // using the parameters embedded in the PHC string, so a malicious
        // stored hash (e.g. m = 2 TiB, t = 2^31-1) would otherwise drive
        // unbounded memory/CPU consumption on every login attempt. Reject
        // parameter sets beyond the verified bounds BEFORE any allocation.
        //
        // Bounds are generous multiples of the production parameters
        // (m = 65,536 KiB, t = 3, p = 1 - see DEFAULT_ARGON2_MEMORY_KB etc.):
        // - m <= 262,144 KiB (256 MiB, 4x production) bounds memory and keeps
        //   verification well under a second on production hardware.
        // - t <= 10 and p <= 8 bound CPU and lane allocation.
        // Existing production hashes (m = 65,536 <= 262,144) verify unchanged.
        if !phc_params_within_bounds(&parsed) {
            return false;
        }
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    }
}

/// Resource bounds applied when verifying untrusted PHC strings (M4.2.2).
///
/// Production hashes use m = 65,536 KiB, t = 3, p = 1. The bounds are generous
/// multiples of the production values so legitimate future parameter upgrades
/// remain verifiable, while attacker-crafted PHC parameters are rejected
/// before any memory allocation:
/// - `MAX_VERIFY_M_COST_KIB` = 256 MiB (4x production): bounds the Argon2
///   memory allocation to ~256 MiB and verification time to well under a
///   second on production hardware.
/// - `MAX_VERIFY_T_COST` = 10 (~3.3x production passes) bounds CPU work.
/// - `MAX_VERIFY_PARALLELISM` = 8 bounds lane allocation.
///
/// Out-of-bounds hashes fail closed (verification returns `false`); they are
/// never silently accepted and never panic. Raising a bound requires
/// measuring the resource impact and documenting the change.
pub const MAX_VERIFY_M_COST_KIB: u64 = 262_144;
pub const MAX_VERIFY_T_COST: u64 = 10;
pub const MAX_VERIFY_PARALLELISM: u64 = 8;

/// Check that the PHC-embedded parameters of a parsed hash fall within the
/// verified resource bounds. Unparseable or missing parameters fail closed.
///
/// The values are read as strings (PHC parameter storage) and parsed as u64 so
/// hostile oversized numbers cannot overflow the comparison.
fn phc_params_within_bounds(parsed: &PasswordHash<'_>) -> bool {
    let within = |name: &str, max: u64| -> bool {
        parsed
            .params
            .get_str(name)
            .and_then(|v| v.parse::<u64>().ok())
            .is_some_and(|v| v <= max)
    };
    within("m", MAX_VERIFY_M_COST_KIB)
        && within("t", MAX_VERIFY_T_COST)
        && within("p", MAX_VERIFY_PARALLELISM)
}
