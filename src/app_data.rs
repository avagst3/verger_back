use crate::services::jwt_service::JwtService;

#[derive(Debug, Clone)]
pub struct AppData {
    pub jwt_service: JwtService,
}
