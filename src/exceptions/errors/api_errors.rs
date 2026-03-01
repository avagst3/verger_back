use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use thiserror::Error;

use crate::exceptions::errors::user_service_errors::UserServiceError;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("User already exists")]
    Conflict,

    #[error("Invalid payload provided")]
    BadRequest(String),

    #[error("Authentication failed")]
    Unauthorized,

    #[error("Internal server error")]
    Internal,
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match *self {
            ApiError::Conflict => StatusCode::CONFLICT,         // 409
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST, // 400
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED, // 401
            ApiError::Internal => StatusCode::INTERNAL_SERVER_ERROR, // 500
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(self.to_string())
    }
}

impl From<UserServiceError> for ApiError {
    fn from(err: UserServiceError) -> Self {
        match err {
            UserServiceError::UserAlreadyExists => ApiError::Conflict,
            UserServiceError::InternalError => ApiError::Internal,
        }
    }
}
