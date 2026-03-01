use crate::{
    app_data::AppData,
    exceptions::errors::{
        api_errors::ApiError, oauth_errors::OAuthError, register_error::RegisterError,
    },
    models::{
        converters::user_insertion_converters::UserInsertionConverter,
        dtos::{
            auth_login_dto::AuthLoginDto, auth_register_dto::AuthRegisterDto,
            auth_response_dto::AuthResponseDto, oauth_verify_dto::OAuthVerifyDto,
        },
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
    path= "/google",
    context_path="/auth",
    description="Method to log and register an user with his google oauth token. The token generation must be handled by the front end",
    request_body = OAuthVerifyDto,
    tag="Authentication",
    responses(
        (status=200, description="Token verified by google service", body= AuthResponseDto),
        (status=400, description="Invalid payload"),
        (status=401, description="Token unverified by google service"),
        (status=409, description="User already registered")
    )
)]
#[post("/google")]
pub async fn verify_auth(
    payload: web::Payload,
    services: web::Data<AppData>,
) -> Result<HttpResponse, ApiError> {
    let body = payload_to_bytes(payload).await;
    let body_data = serde_json::from_slice::<OAuthVerifyDto>(&body)
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let checked_access = verify_google_access_token(body_data.client_token)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    let insertion = services.user_service.identify_google_user(checked_access)?;
    Ok(HttpResponse::Ok().json(insertion))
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
        Err(_) => HttpResponse::BadRequest().json(""),
    }
}
