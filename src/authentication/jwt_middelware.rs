use actix_web::{Error, dev::ServiceRequest, error::ErrorUnauthorized};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use jsonwebtoken::{DecodingKey, Validation, decode};
use std::env;

use crate::models::dtos::jwt_dto::JwtDto;

pub async fn jwt_validator(
    req: ServiceRequest,
    credentials: BearerAuth,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    let token = credentials.token();
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");

    let validation = Validation::new(jsonwebtoken::Algorithm::HS256);

    match decode::<JwtDto>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_ref()),
        &validation,
    ) {
        Ok(_tokent_data) => Ok(req),
        Err(_) => Err((ErrorUnauthorized("Invalid_jwt"), req)),
    }
}
