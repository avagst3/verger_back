use thiserror::Error;

#[derive(Debug, Error)]
pub enum HashError {
    #[error("Failed to hash the password")]
    HashingFailed,
    #[error("Invalid password")]
    VerificationFailed,
}
