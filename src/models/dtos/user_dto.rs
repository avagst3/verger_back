use crate::schema::users;
use diesel::prelude::Insertable;

#[derive(Insertable)]
#[diesel(table_name=users)]
pub struct UserDto {
    pub email: String,
    pub display_name: String,
}
