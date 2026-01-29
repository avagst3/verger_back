use serde::{Serialize,Deserialize};
use diesel::prelude::*;
use  uuid::Uuid;
use super::users::User;

#[derive(Debug, Serialize, Deserialize, Queryable, Selectable, Identifiable, Associations,Insertable)]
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