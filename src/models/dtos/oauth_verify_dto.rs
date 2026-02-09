use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize,ToSchema)]
pub struct OAuthVerifyDto {
    #[schema(example = "O1SRCUgh3eoeuZr8qGRtFb0eZkQa", required= true)]
    pub client_token : String,
}