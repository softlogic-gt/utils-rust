use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

/// The columns of the application's `users` table that the screens read and write.
///
/// The application keeps its own `User`; this one only names the table so the screens do not depend on the
/// application's type, and any other column of the table keeps its default.
#[model(table = "users")]
pub struct AdminUser {
    pub id: u64,
    pub name: String,
    pub email: String,
    #[default]
    pub active: bool,
    #[serde(skip)]
    pub password: PasswordHash,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
