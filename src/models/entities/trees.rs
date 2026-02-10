use super::fruits::Fruit;
use super::orchards::Orchard;
use super::users::User;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(
    Debug, Serialize, Deserialize, Queryable, Selectable, Identifiable, Insertable, Associations,
)]
#[diesel(belongs_to(Fruit, foreign_key = fruitid))]
#[diesel(belongs_to(Orchard, foreign_key = orchardid))]
#[diesel(belongs_to(User))]
#[diesel(table_name=crate::schema::trees)]
pub struct Tree {
    pub id: Uuid,
    pub user_id: Uuid,
    pub orchardid: Uuid,
    pub fruitid: Option<Uuid>,
    pub name: String,
    pub row: String,
    pub column: String,
    pub dateplant: i32,
}
