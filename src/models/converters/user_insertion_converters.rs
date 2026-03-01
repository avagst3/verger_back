/// Struct to aggregate data to build the user insertion query
///
/// Reminder : The user insertion query Insert a new user (email,name) and link to it an identity (password,...)
///
/// # Fields
///
/// - `email` (`String`) - Email of the user
/// - `name` (`String`) - Username of the user
/// - `provider` (`String`) - Provider user : "google" or "default"
/// - `provider_id` (`String`) - Can be the user provider id if use google oauth or username for default
/// - `password_hash` (`Option<String>`) - If use default register method hash the password
///
/// # Examples
///
/// ```
/// use crate::...;
///
/// let s = UserInsertionConverter {
///     email: value,
///     name: value,
///     provider: value,
///     provider_id: value,
///     password_hash: value,
/// };
/// ```
pub struct UserInsertionConverter {
    pub email: String,
    pub name: String,
    pub provider: String,
    pub provider_id: String,
    pub password_hash: Option<String>,
}
