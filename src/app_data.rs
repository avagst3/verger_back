use crate::{
    core::jwt_utils::JwtUtil, repositories::user_repository::UserRepository,
    services::user_service::UserService,
};

#[derive(Debug, Clone)]
pub struct AppData {
    pub jwt_util: JwtUtil,
    pub user_service: UserService,
}
