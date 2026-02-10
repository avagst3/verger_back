use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct OAuthVerifyResponseDto {
    #[schema(example = "test@gmail.com")]
    pub email: Option<String>,
    #[schema(example = "username")]
    pub name: Option<String>,
    #[schema(example = "O1SRCUgh3eoeuZr8qGRtFb0eZkQa")]
    pub sub: String,
}
