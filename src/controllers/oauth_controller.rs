use actix_web::{HttpResponse, post, web};
use futures::StreamExt;
use crate::{models::dtos::oauth_verify_dto::OAuthVerifyDto, services::oauth_service::verify_google_access_token};

pub fn oauth_controller_route(cfg: &mut web::ServiceConfig)  {
    let _ = cfg.service(
        web::scope("/auth")
                    .service(verify_auth)
    );   
}

#[post("/")]
pub async  fn verify_auth(mut payload: web::Payload) -> HttpResponse {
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
                Ok(_) => todo!(),
                Err(_) => todo!(),
            }
        },
        Err(e) => {},
    }
    HttpResponse::Ok().finish()
}