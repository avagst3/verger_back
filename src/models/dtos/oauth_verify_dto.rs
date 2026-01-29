use serde::Deserialize;

#[derive(Deserialize)]
pub struct OAuthVerifyDto {
    pub client_token : String,
}