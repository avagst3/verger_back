use utoipa::OpenApi;
use crate::controllers::oauth_controller::__path_verify_auth;

#[derive(OpenApi)]
#[openapi(
    paths(
        verify_auth,
    )
)]
pub struct ApiDoc;

