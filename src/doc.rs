use crate::controllers::oauth_controller::{__path_log, __path_register, __path_verify_auth};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(verify_auth, register, log),
    info(
        title = "Verger back",
        description = "Verger application API for sync and backup data",
        license(name = "MIT"),
        contact(name = "Cr0ustyCr4be", email = "lacheteaua@gmail.com")
    )
)]
pub struct ApiDoc;
