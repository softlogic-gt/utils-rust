use laravel::config::Section;

/// Settings of the admin screens, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct AdminConfig {
    /// The template the screens extend: it needs the blocks `title`, `page_title`, `breadcrumb` and `content`.
    #[env("ADMIN_LAYOUT", default = "layouts.app")]
    pub layout: String,
}
