use crate::{
    app_data::AppData,
    exceptions::errors::api_errors::ApiError,
    models::{
        converters::user_insertion_converters::UserInsertionConverter,
        dtos::{
            auth_login_dto::AuthLoginDto, auth_register_dto::AuthRegisterDto,
            auth_response_dto::AuthResponseDto, oauth_verify_dto::OAuthVerifyDto,
        },
    },
    services::oauth_service::verify_google_access_token,
    utils::hash_password::hash_password,
};
use actix_web::{HttpResponse, post, web};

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
        (status=409, description="User already registered"),
        (status=500, description="User already registered")
    )
)]
#[post("/google")]
pub async fn verify_auth(
    payload: web::Json<OAuthVerifyDto>,
    services: web::Data<AppData>,
) -> Result<HttpResponse, ApiError> {
    // get payload as json
    let body_data = payload.into_inner();
    let checked_access = verify_google_access_token(body_data.client_token)
        .await
        .map_err(|_| ApiError::Unauthorized)?;
    let mut insertion = services.user_service.identify_google_user(checked_access)?;
    let user_token = services
        .jwt_service
        .generate()
        .map_err(|_| ApiError::Internal)?;
    insertion.set_token(user_token);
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
        (status=409, description="Credentials already exist in database")
    )
)]
#[post("/register")]
pub async fn register(
    payload: web::Json<AuthRegisterDto>,
    services: web::Data<AppData>,
) -> Result<HttpResponse, ApiError> {
    let body_data = payload.into_inner();
    let hash = hash_password(body_data.password.as_str()).map_err(|_| ApiError::Internal)?;
    let query_content = UserInsertionConverter {
        email: body_data.email.clone(),
        name: body_data.name,
        provider: "default".to_string(),
        provider_id: body_data.email,
        password_hash: Some(hash),
    };

    let mut query = services.user_service.register_user(query_content)?;
    let user_token = services
        .jwt_service
        .generate()
        .map_err(|_| ApiError::Internal)?;
    query.set_token(user_token);
    Ok(HttpResponse::Ok().json(query))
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
pub async fn log(
    payload: web::Json<AuthLoginDto>,
    services: web::Data<AppData>,
) -> Result<HttpResponse, ApiError> {
    let body_data = payload.into_inner();
    let query_data = services
        .user_service
        .check_user(body_data.email, body_data.password)?;
    if query_data.0 {
        let user_token = services
            .jwt_service
            .generate()
            .map_err(|_| ApiError::Internal)?;
        let response_body = AuthResponseDto {
            name: query_data.1.display_name,
            email: Some(query_data.1.email),
            token: user_token,
        };
        Ok(HttpResponse::Ok().json(response_body))
    } else {
        Err(ApiError::Unauthorized)
    }
}
