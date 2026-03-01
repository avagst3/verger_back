use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OAuthError {
    #[error("Google token verification failed")]
    BadTokenError(#[from] google_oauth::Error),

    #[error("Invalid request payload")]
    InvalidPayload(#[from] serde_json::Error),
}

impl ResponseError for OAuthError {
    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        HttpResponse::build(self.status_code()).json(self.to_string())
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match *self {
            OAuthError::BadTokenError(_) => StatusCode::UNAUTHORIZED,
            OAuthError::InvalidPayload(_) => StatusCode::BAD_REQUEST,
        }
    }
}
