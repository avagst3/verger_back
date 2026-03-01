use diesel::{
    PgConnection,
    prelude::*,
    r2d2::{ConnectionManager, Pool},
};

use crate::{
    exceptions::errors::repo_error::RepoError,
    insert_new,
    models::{
        converters::user_insertion_converters::UserInsertionConverter,
        dtos::{identity_dto::IdentityDto, user_dto::UserDto},
        entities::{identities::Identity, users::User},
    },
    schema::{identities, users},
    services::db_service::DB,
};

#[derive(Debug, Clone)]
pub struct UserRepository {
    pool: Pool<ConnectionManager<PgConnection>>,
}

impl UserRepository {
    pub fn new() -> Self {
        UserRepository {
            pool: DB.connection.clone(),
        }
    }
    /// Manage user insertion
    ///
    /// # Arguments
    ///
    /// - `&self` (`undefined`) - Describe this parameter.
    /// - `payload` (`UserInsertionConverter`) - Describe this parameter.
    ///
    /// # Returns
    ///
    /// - `Result<(User, Identity), QueryError>` - Describe the return value.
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
    /// let _ = add_user();
    /// ```
    pub fn add_user(&self, payload: UserInsertionConverter) -> Result<(User, Identity), RepoError> {
        let user = UserDto {
            email: payload.email,
            display_name: payload.name,
        };

        let mut conn = self.pool.get()?;

        let user_insert = insert_new!(users::table, User, user, &mut conn)?;

        let identity = IdentityDto {
            user_id: user_insert.id,
            provider: payload.provider,
            provider_id: payload.provider_id,
            password_hash: payload.password_hash,
        };

        let identity_insert = insert_new!(identities::table, Identity, identity, &mut conn)?;
        Ok((user_insert, identity_insert))
    }
    pub fn delete_user() {}
    pub fn update_user() {}
    pub fn find_user_by_email(&self, email: String) -> Result<Option<(User, Identity)>, RepoError> {
        let mut conn = self.pool.get().expect("Failed to get connection");
        let result = users::table
            .inner_join(identities::table)
            .filter(identities::provider.eq("default"))
            .filter(users::email.eq(email))
            .select((users::all_columns, identities::all_columns))
            .first::<(User, Identity)>(&mut conn)
            .optional()?;
        Ok(result)
    }
    pub fn find_user_by_google_id(&self, provider_id: &str) -> Result<Option<User>, RepoError> {
        let mut conn = self.pool.get().expect("Failed to get connection");

        // Example Diesel query joining users and identities
        let user = users::table
            .inner_join(identities::table)
            .filter(identities::provider.eq("google"))
            .filter(identities::provider_id.eq(provider_id))
            .select(users::all_columns)
            .first::<User>(&mut conn)
            .optional()?; // .optional() turns Diesel's NotFound error into an Ok(None)

        Ok(user)
    }
}
