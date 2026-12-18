use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    #[serde(default)]
    pub email: String,
    pub password_hash: String,
    pub is_admin: bool,
    pub created_at: f64,
}

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_use_unique_salts_and_verify_only_the_right_password() {
        let hash = hash_password("example").unwrap();
        assert_ne!(hash, hash_password("example").unwrap());
        assert!(verify_password("example", &hash));
        assert!(!verify_password("different", &hash));
        assert!(!verify_password("example", "invalid hash"));
    }
}
