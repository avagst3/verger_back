use actix_web::{HttpResponse, Responder, ResponseError, post, web};
use futures::StreamExt;
use crate::{exceptions::errors::oauth_errors::OAuthError, models::dtos::{oauth_verify_dto::OAuthVerifyDto, oauth_verify_response_dto::OAuthVerifyResponseDto}, services::oauth_service::verify_google_access_token};

pub fn oauth_controller_route(cfg: &mut web::ServiceConfig)  {
    let _ = cfg.service(
        web::scope("/auth")
                    .service(verify_auth)
    );   
}
#[utoipa::path(
    post,
    path= "/auth/verify",
    request_body = OAuthVerifyDto,
    responses(
        (status=200, description="Token verified by google service", body= OAuthVerifyResponseDto),
        (status=400, description="Invalid payload"),
        (status=401, description="Token unverified by google service")
    )
)]
#[post("/verify")]
pub async  fn verify_auth(mut payload: web::Payload) -> impl Responder{
    let mut body = web::BytesMut::new();
    while let Some(chunk) = payload.next().await  {
        let chunk = chunk.unwrap();
        body.extend_from_slice(&chunk);
    }

    let body_data = serde_json::from_slice::<OAuthVerifyDto>(&body);
    match body_data {
        Ok(dto) => {
            let checked_access = verify_google_access_token(dto.client_token).await;
            match checked_access {
                Ok(payload) => {
                    let body = OAuthVerifyResponseDto{email:payload.email,name:payload.name,sub:payload.sub};
                    HttpResponse::Ok().json(body)
                },
                Err(_) => OAuthError::BadTokenError.error_response(),
            }
        },
        Err(_) => OAuthError::InvalidPayload.error_response(),
    }
}