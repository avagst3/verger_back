use diesel::prelude::*;
use serde::{Serialize,Deserialize};
use uuid::Uuid;

#[derive(Debug,Serialize,Deserialize,Identifiable,Queryable,Selectable,Insertable)]
#[diesel(table_name=crate::schema::fruits)]
pub struct Fruit{
    pub id : Uuid,
    pub name :String,
    pub description : String,
    pub timeripe : String,
    pub timeplant : String,
    pub type_ : String,
    pub illustrationpath : Option<String>
}