use std::sync::Arc;

use google_oauth::GooglePayload;

use crate::{
    exceptions::errors::{repo_error::RepoError, user_service_errors::UserServiceError},
    models::{
        converters::user_insertion_converters::UserInsertionConverter,
        dtos::auth_response_dto::AuthResponseDto,
    },
    repositories::user_repository::UserRepository,
};

#[derive(Debug, Clone)]
pub struct UserService {
    repository: Arc<UserRepository>,
}

impl UserService {
    pub fn new(repo: Arc<UserRepository>) -> Self {
        Self { repository: repo }
    }

    pub fn add_user(&self, payload: UserInsertionConverter) {
        self.repository.add_user(payload);
    }

    fn add_google_user(&self, payload: GooglePayload) -> Result<AuthResponseDto, UserServiceError> {
        let email = payload.email.unwrap();
        let name = payload.name.unwrap();
        let provider = "google".to_string();
        let provider_id = payload.sub;
        let password_hash = None;

        let data = UserInsertionConverter {
            name: name,
            email: email,
            provider: provider,
            provider_id: provider_id,
            password_hash: password_hash,
        };
        let query = self.repository.add_user(data);
        match query {
            Ok(data) => Ok(AuthResponseDto {
                email: Some(data.0.email),
                name: data.0.display_name,
                token: "".to_string(),
            }),
            Err(RepoError::UniqueViolation) => Err(UserServiceError::UserAlreadyExists),
            Err(e) => Err(UserServiceError::InternalError),
        }
    }
    pub fn identify_google_user(
        &self,
        payload: GooglePayload,
    ) -> Result<AuthResponseDto, UserServiceError> {
        let user = self
            .repository
            .find_user_by_google_id(&payload.sub)
            .map_err(|_| UserServiceError::InternalError)?;

        if let Some(user_data) = user {
            return Ok(AuthResponseDto {
                email: Some(user_data.email),
                name: user_data.display_name,
                token: "".to_string(),
            });
        } else {
            let insertion = self.add_google_user(payload)?;
            return Ok(insertion);
        }
    }
}
