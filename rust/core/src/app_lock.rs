use crate::{fail, Result};
use pbkdf2::pbkdf2_hmac;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use subtle::ConstantTimeEq;

/// Device-local verifier for the app screen. Ledger storage and backups are separate.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppLock {
    salt: [u8; 16],
    verifier: [u8; 32],
}

impl AppLock {
    pub fn new(password: &str, salt: [u8; 16]) -> Result<Self> {
        if !(8..=256).contains(&password.chars().count()) || password.trim().is_empty() {
            return fail("Use a password of 8 to 256 characters.");
        }
        Ok(Self {
            salt,
            verifier: derive(password, &salt),
        })
    }

    pub fn verifies(&self, password: &str) -> bool {
        password.len() <= 1024 && bool::from(derive(password, &self.salt).ct_eq(&self.verifier))
    }
}

fn derive(password: &str, salt: &[u8; 16]) -> [u8; 32] {
    let mut verifier = [0; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, 600_000, &mut verifier);
    verifier
}
