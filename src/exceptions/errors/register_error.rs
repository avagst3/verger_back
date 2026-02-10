use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use derive_more::{Display, Error};

#[derive(Debug, Display, Error)]
pub enum RegisterError {
    #[display("Email already exist in table")]
    AlreadyExistError,

    #[display("Invalid request payload")]
    InvalidPayload,
}

impl ResponseError for RegisterError {
    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        HttpResponse::build(self.status_code()).json(self.to_string())
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match *self {
            RegisterError::AlreadyExistError => StatusCode::UNAUTHORIZED,
            RegisterError::InvalidPayload => StatusCode::BAD_REQUEST,
        }
    }
}
