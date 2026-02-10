use crate::{
    app_data::AppData,
    exceptions::errors::{
        login_error::LoginError, oauth_errors::OAuthError, register_error::RegisterError,
    },
    models::dtos::{
        auth_login_dto::AuthLoginDto, auth_register_dto::AuthRegisterDto,
        auth_response_dto::AuthResponseDto, oauth_verify_dto::OAuthVerifyDto,
    },
    services::oauth_service::verify_google_access_token,
    utils::payload_to_bytes::payload_to_bytes,
};
use actix_web::{HttpResponse, Responder, ResponseError, post, web};
use futures::{StreamExt, lock::Mutex};

pub fn oauth_controller_route(cfg: &mut web::ServiceConfig) {
    let _ = cfg.service(
        web::scope("/auth")
            .service(verify_auth)
            .service(register)
            .service(log),
    );
}
#[utoipa::path(
    post,
    path= "/verify",
    context_path="/auth",
    description="Method to log and register an user with his google oauth token. The token generation must be handled by the front end",
    request_body = OAuthVerifyDto,
    tag="Authentication",
    responses(
        (status=200, description="Token verified by google service", body= AuthResponseDto),
        (status=400, description="Invalid payload"),
        (status=401, description="Token unverified by google service")
    )
)]
#[post("/verify")]
pub async fn verify_auth(payload: web::Payload, services: web::Data<AppData>) -> impl Responder {
    let body = payload_to_bytes(payload).await;
    let body_data = serde_json::from_slice::<OAuthVerifyDto>(&body);

    match body_data {
        Ok(dto) => {
            let checked_access = verify_google_access_token(dto.client_token).await;
            match checked_access {
                Ok(_payload) => {
                    let token = services.jwt_service.generate().unwrap();
                    let response_body = AuthResponseDto { token: token };
                    HttpResponse::Ok().json(response_body)
                }
                Err(_) => OAuthError::BadTokenError.error_response(),
            }
        }
        Err(_) => OAuthError::InvalidPayload.error_response(),
    }
}

#[utoipa::path(
    post,
    path= "/register",
    context_path="/auth",
    description="Register a user using standard method (raw email, username and password)",
    tag="Authentication",
    request_body=AuthRegisterDto,
    responses(
        (status=200, description="User registered without error", body= AuthResponseDto),
        (status=400, description="Invalid payload"),
        (status=401, description="Credentials already exist in database")
    )
)]
#[post("/register")]
pub async fn register(payload: web::Payload, services: web::Data<AppData>) -> impl Responder {
    let body = payload_to_bytes(payload).await;
    let body_data = serde_json::from_slice::<AuthRegisterDto>(&body);
    match body_data {
        Ok(dto) => HttpResponse::Ok().json(""),
        Err(_) => RegisterError::InvalidPayload.error_response(),
    }
}

#[utoipa::path(
    post,
    path= "/log",
    context_path="/auth",
    description="Log user using email and password",
    tag="Authentication",
    request_body=AuthLoginDto,
    responses(
        (status=200, description="User logged", body= AuthResponseDto),
        (status=400, description="Invalid payload"),
        (status=401, description="Invalid credentials")
    )
)]
#[post("/log")]
pub async fn log(payload: web::Payload, services: web::Data<AppData>) -> impl Responder {
    let body = payload_to_bytes(payload).await;
    let body_data = serde_json::from_slice::<AuthRegisterDto>(&body);
    match body_data {
        Ok(dto) => HttpResponse::Ok().json(""),
        Err(_) => LoginError::InvalidPayload.error_response(),
    }
}
