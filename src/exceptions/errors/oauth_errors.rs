use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use derive_more::{Display,Error};

#[derive(Debug,Display,Error)]
pub enum OAuthError {
    #[display("Google token verification failed")]
    BadTokenError,
    
    #[display("Invalid request payload")]
    InvalidPayload,
}

impl ResponseError for OAuthError {
    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        HttpResponse::build(self.status_code())
            .json(self.to_string())
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match *self {
            OAuthError::BadTokenError => StatusCode::UNAUTHORIZED,
            OAuthError::InvalidPayload => StatusCode::BAD_REQUEST,
        }
    }
}