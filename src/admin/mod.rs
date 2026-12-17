//! Users, roles and profile screens: the port of the admin controllers of `csgt/utils`.
//!
//! Add [`AdminServiceProvider`], mount [`routes`] inside `routing.web(..)` and run `admin:publish`. See
//! `docs/usage.md` for what the application registers.

mod access;
mod commands;
mod config;
mod profile;
mod roles;
mod routes;
mod user;
mod users;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use self::commands::publish;
pub use self::config::AdminConfig;
pub use self::routes::routes;

/// Registers the package in an application: `providers.add(csgt_utils::admin::AdminServiceProvider)`.
pub struct AdminServiceProvider;

impl ServiceProvider for AdminServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views().namespace("csgt_admin", laravel::embed!("resources/views"));
    }
}
