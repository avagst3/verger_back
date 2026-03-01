use super::users::User;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(
    Debug, Serialize, Deserialize, Identifiable, Queryable, Selectable, Insertable, Associations,
)]
#[diesel(belongs_to(User))]
#[diesel(table_name=crate::schema::fruits)]
pub struct Fruit {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: String,
    pub timeripe: String,
    pub timeplant: String,
    pub type_: String,
    pub illustrationpath: Option<String>,
}
