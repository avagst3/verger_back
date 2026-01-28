use diesel::prelude::*;
use serde::{Serialize,Deserialize};
use uuid::Uuid;
use super::trees::Tree;

#[derive(Debug,Selectable,Serialize,Deserialize,Associations,Identifiable,Insertable)]
#[diesel(belongs_to(Tree, foreign_key= treeid))]
#[diesel(table_name=crate::schema::comments)]
pub struct Comment{
    pub id : Uuid,
    pub treeid : Uuid,
    pub data : String,
}