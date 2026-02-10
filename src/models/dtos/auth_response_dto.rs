use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponseDto {
    #[schema(example = "O1SRCUgh3eoeuZr8qGRtFb0eZkQa")]
    pub token: String,
}
