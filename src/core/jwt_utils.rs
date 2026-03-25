use std::{
    env,
    time::{self, UNIX_EPOCH},
};

use dotenvy::dotenv;

use crate::models::dtos::jwt_dto::JwtDto;

#[derive(Debug, Clone)]
pub struct JwtUtil {
    secret: String,
}

impl JwtUtil {
    pub fn new() -> Self {
        dotenv().ok();
        let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        JwtUtil { secret: jwt_secret }
    }

    pub fn generate(&self) -> Result<String, jsonwebtoken::errors::Error> {
        let expiration_time = std::time::SystemTime::now()
            .checked_add(time::Duration::from_hours(24))
            .unwrap()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let claim = JwtDto {
            iss: "".to_owned(),
            sub: "Verger backend".to_owned(),
            exp: expiration_time,
            aud: "Cr0ustyCr4b3".to_owned(),
        };
        let header = jsonwebtoken::Header::default();
        let secret = jsonwebtoken::EncodingKey::from_secret(&self.secret.as_bytes());
        jsonwebtoken::encode(&header, &claim, &secret)
    }
}
