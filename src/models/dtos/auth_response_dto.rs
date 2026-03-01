use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponseDto {
    #[schema(example = "test@test.mail")]
    pub email: Option<String>,
    #[schema(example = "username")]
    pub name: Option<String>,
    #[schema(example = "O1SRCUgh3eoeuZr8qGRtFb0eZkQa")]
    pub token: String,
}

impl AuthResponseDto {
    pub fn set_token(&mut self, token: String) {
        self.token = token;
    }
}
