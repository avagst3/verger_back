use std::sync::Arc;

use google_oauth::GooglePayload;

use crate::{
    exceptions::errors::{repo_error::RepoError, user_service_errors::UserServiceError},
    models::{
        converters::user_insertion_converters::UserInsertionConverter,
        dtos::auth_response_dto::AuthResponseDto, entities::users::User,
    },
    repositories::user_repository::UserRepository,
    utils::hash_password::verify_password,
};

#[derive(Debug, Clone)]
pub struct UserService {
    repository: Arc<UserRepository>,
}

impl UserService {
    pub fn new(repo: Arc<UserRepository>) -> Self {
        Self { repository: repo }
    }

    pub fn register_user(
        &self,
        payload: UserInsertionConverter,
    ) -> Result<AuthResponseDto, UserServiceError> {
        let insertion = self.repository.add_user(payload);
        match insertion {
            Ok(query_result) => Ok(AuthResponseDto {
                email: Some(query_result.0.email),
                name: query_result.0.display_name,
                token: "".to_string(),
            }),
            Err(RepoError::UniqueViolation) => Err(UserServiceError::UserAlreadyExists),
            Err(_) => Err(UserServiceError::InternalError),
        }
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
            Err(_) => Err(UserServiceError::InternalError),
        }
    }
    /// Method to use when register / log using the google auth method
    ///
    /// # Arguments
    ///
    /// - `&self` (`undefined`) - Describe this parameter.
    /// - `payload` (`GooglePayload`) - Describe this parameter.
    ///
    /// # Returns
    ///
    /// - `Result<AuthResponseDto, UserServiceError>` - Describe the return value.
    ///
    /// # Errors
    ///
    /// Describe possible errors.
    ///
    /// # Examples
    ///
    /// ```
    /// use crate::...;
    ///
    /// let _ = identify_google_user();
    /// ```
    pub fn identify_google_user(
        &self,
        payload: GooglePayload,
    ) -> Result<AuthResponseDto, UserServiceError> {
        let user = self.repository.find_user_by_google_id(&payload.sub)?;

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
    pub fn check_user(
        &self,
        user_email: String,
        user_password: String,
    ) -> Result<(bool, User), UserServiceError> {
        if let Some((user, identity)) = self.repository.find_user_by_email(user_email)? {
            if let Some(hash) = identity.password_hash {
                let is_valid = verify_password(user_password.as_str(), hash.as_str())
                    .map_err(|_| UserServiceError::InternalError)?;
                Ok((is_valid, user))
            } else {
                Err(UserServiceError::InternalError)
            }
        } else {
            Err(UserServiceError::UserNotFound)
        }
    }
}
