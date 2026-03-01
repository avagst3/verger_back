use super::users::User;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(
    Debug, Serialize, Deserialize, Queryable, Selectable, Identifiable, Associations, Insertable,
)]
#[diesel(belongs_to(User))]
#[diesel(table_name = crate::schema::orchards)]
pub struct Orchard {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub location: String,
    pub illustrationpath: Option<String>,
    pub mappath: Option<String>,
}
