use crate::{
    repositories::user_repository::UserRepository,
    services::{jwt_service::JwtService, user_service::UserService},
};

#[derive(Debug, Clone)]
pub struct AppData {
    pub jwt_service: JwtService,
    pub user_service: UserService,
}
