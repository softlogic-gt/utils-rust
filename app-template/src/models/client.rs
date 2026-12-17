use laravel::model::model;
use laravel::time::Timestamp;

/// The example CRUD (`/catalogs/clients`): copy it and `src/http/handlers/catalogs/clients.rs` for a new screen.
#[model]
pub struct Client {
    pub id: u64,
    pub name: String,
    pub email: Option<String>,
    #[default]
    pub active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
