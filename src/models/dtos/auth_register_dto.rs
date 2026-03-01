use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct AuthRegisterDto {
    #[schema(example = "username", required = true)]
    pub name: String,
    #[schema(example = "test@test.mail", required = true)]
    pub email: String,
    #[schema(example = "0xFF44!IA2R_0WN3RS", required = true)]
    pub password: String,
}
