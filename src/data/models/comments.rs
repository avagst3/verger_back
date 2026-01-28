use diesel::prelude::*;
use serde::{Serialize,Deserialize};
use uuid::Uuid;
use super::trees::Tree;
use super::users::User;

#[derive(Debug,Selectable,Serialize,Deserialize,Associations,Identifiable,Insertable)]
#[diesel(belongs_to(Tree, foreign_key= treeid))]
#[diesel(belongs_to(User))]
#[diesel(table_name=crate::schema::comments)]
pub struct Comment{
    pub id : Uuid,
    pub user_id : Uuid,
    pub treeid : Uuid,
    pub data : String,
}