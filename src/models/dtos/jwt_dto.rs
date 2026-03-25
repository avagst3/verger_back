use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize)]
pub struct JwtDto {
    pub iss: String,
    pub sub: String,
    pub aud: String,
    pub exp: u64,
}
