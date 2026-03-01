use crate::schema::identities;
use diesel::Insertable;
use uuid::Uuid;

#[derive(Debug, Insertable)]
#[diesel(table_name=identities)]
pub struct IdentityDto {
    pub user_id: Uuid,
    pub provider: String,
    pub provider_id: String,
    pub password_hash: Option<String>,
}
