use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use derive_more::{Display, Error};

#[derive(Debug, Display, Error)]
pub enum LoginError {
    #[display("Email or password invalid")]
    InvalidCredentialError,

    #[display("Invalid request payload")]
    InvalidPayload,
}

impl ResponseError for LoginError {
    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        HttpResponse::build(self.status_code()).json(self.to_string())
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match *self {
            LoginError::InvalidCredentialError => StatusCode::UNAUTHORIZED,
            LoginError::InvalidPayload => StatusCode::BAD_REQUEST,
        }
    }
}
