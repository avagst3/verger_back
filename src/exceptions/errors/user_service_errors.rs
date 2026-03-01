use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserServiceError {
    #[error("User already exists")]
    UserAlreadyExists,

    #[error("Internal server error")]
    InternalError, // Hide the DB implementation details from the user
}
