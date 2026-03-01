use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Queryable, Selectable, Serialize, Deserialize, Identifiable, Insertable)]
#[diesel(belongs_to(User))]
#[diesel(table_name = crate::schema::identities)]
pub struct Identity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub provider: String,
    pub provider_id: String,
    pub password_hash: Option<String>,
}
