use thiserror::Error;

use crate::exceptions::errors::repo_error::RepoError;

#[derive(Debug, Error)]
pub enum UserServiceError {
    #[error("User already exists")]
    UserAlreadyExists,

    #[error("Internal server error")]
    InternalError, // Hide the DB implementation details from the user

    #[error("User not found")]
    UserNotFound,
}

impl From<RepoError> for UserServiceError {
    fn from(value: RepoError) -> Self {
        match value {
            RepoError::UniqueViolation => UserServiceError::UserAlreadyExists,
            RepoError::NotFound => UserServiceError::UserNotFound,
            _ => UserServiceError::InternalError,
        }
    }
}
