use diesel::{
    r2d2,
    result::{DatabaseErrorKind, Error as DieselError},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepoError {
    #[error("Record already exists")]
    UniqueViolation,

    #[error("Record not found")]
    NotFound,

    #[error("Database error: {0}")]
    Internal(#[source] DieselError), // Catch-all for connection drops, syntax errors, etc.

    #[error("Failed to get database connection: {0}")]
    ConnectionError(#[source] r2d2::PoolError),
}

impl From<r2d2::PoolError> for RepoError {
    fn from(error: r2d2::PoolError) -> Self {
        RepoError::ConnectionError(error)
    }
}

// Helper to easily map Diesel errors to our RepoError
impl From<DieselError> for RepoError {
    fn from(error: DieselError) -> Self {
        match error {
            DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _) => {
                RepoError::UniqueViolation
            }
            DieselError::NotFound => RepoError::NotFound,
            _ => RepoError::Internal(error),
        }
    }
}
