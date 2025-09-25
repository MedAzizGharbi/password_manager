use base64;
use rand::TryRngCore;
use rand::rngs::OsRng;

/// Generate a random salt (16 bytes) and return as base64 string
pub fn generate_salt() -> String {
    let mut salt_bytes = [0u8; 16];
    OsRng.try_fill_bytes(&mut salt_bytes);
    base64::encode(salt_bytes)
}

// Placeholder for future key derivation / encryption
pub fn derive_key(_password: &str, _salt: &str) -> Vec<u8> {
    // Use Argon2 here later
    vec![0u8; 32]
}
