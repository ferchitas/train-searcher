//! Owner password hashing (Argon2id, PHC string) and verification (R4).

use argon2::{Argon2, PasswordHasher, PasswordVerifier};

/// Minimum accepted password length for `hash-password`.
pub const MIN_PASSWORD_LEN: usize = 12;

/// Failure while hashing a new password.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PasswordError {
    /// The password is shorter than [`MIN_PASSWORD_LEN`] characters.
    #[error("password must have at least {MIN_PASSWORD_LEN} characters")]
    TooShort,
    /// The hashing backend failed.
    #[error("cannot hash password: {0}")]
    Hashing(String),
}

/// Hashes `password` with Argon2id (default OWASP parameters, random salt)
/// and returns the PHC string to store in `TS_OWNER_PASSWORD_HASH`.
///
/// # Errors
/// [`PasswordError::TooShort`] for short passwords; [`PasswordError::Hashing`] on backend failure.
pub fn hash_password(password: &str) -> Result<String, PasswordError> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(PasswordError::TooShort);
    }
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|e| PasswordError::Hashing(e.to_string()))
}

/// Checks `password` against the PHC `hash` in constant time.
///
/// Returns `false` for wrong passwords and for malformed hashes alike, so the
/// caller can only report a generic login error.
#[must_use]
pub fn verify_password(password: &str, hash: &str) -> bool {
    Argon2::default()
        .verify_password(password.as_bytes(), hash)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &str = "correct horse battery";

    #[test]
    fn hashes_in_argon2id_phc_format() {
        let hash = hash_password(PASSWORD).unwrap();

        assert!(hash.starts_with("$argon2id$v=19$"), "{hash}");
    }

    #[test]
    fn uses_a_random_salt() {
        assert_ne!(
            hash_password(PASSWORD).unwrap(),
            hash_password(PASSWORD).unwrap()
        );
    }

    #[test]
    fn verifies_the_right_password() {
        let hash = hash_password(PASSWORD).unwrap();

        assert!(verify_password(PASSWORD, &hash));
    }

    #[test]
    fn rejects_a_wrong_password() {
        let hash = hash_password(PASSWORD).unwrap();

        assert!(!verify_password("correct horse battery!", &hash));
    }

    #[test]
    fn rejects_a_malformed_hash() {
        assert!(!verify_password(PASSWORD, "not-a-phc-string"));
    }

    #[test]
    fn refuses_short_passwords() {
        assert_eq!(hash_password("short"), Err(PasswordError::TooShort));
    }

    #[test]
    fn counts_characters_not_bytes() {
        assert_eq!(hash_password("ñññññññññññ"), Err(PasswordError::TooShort));
        assert!(hash_password("ññññññññññññ").is_ok());
    }
}
