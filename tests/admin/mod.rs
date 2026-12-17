#![allow(dead_code)]

use csgt_cancerbero::{CancerberoServiceProvider, Permissions, Section};
use csgt_crud::CrudServiceProvider;
use csgt_utils::admin::AdminServiceProvider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{Users, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

laravel::db::migrations!(fn app_migrations = "tests/database/migrations");

/// The application's own user model; the package never defines it.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub const SECTIONS: &[Section] = &[
    Section::new("Usuarios", "Catálogos - Usuarios", "catalogs.users", 100),
    Section::new("Roles", "Catálogos - Roles", "catalogs.roles", 200),
    Section::new("Ventas", "Reportes - Ventas", "reports.sales", 300).permissions(Permissions::Index),
];

struct TestViews;

impl laravel::foundation::ServiceProvider for TestViews {
    fn register(&self, app: &mut laravel::container::Registrar) {
        app.views().namespace("test", laravel::embed!("tests/resources/views"));
    }
}

/// An application with the package mounted on a fresh MySQL database.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(CancerberoServiceProvider);
            providers.add(CrudServiceProvider);
            providers.add(AdminServiceProvider);
            providers.add(TestViews);
        })
        .with_envs([
            ("CRUD_LOCALE", "es"),
            ("CRUD_LAYOUT", "test::layouts.app"),
            ("ADMIN_LAYOUT", "test::layouts.app"),
            ("CANCERBERO_GOD_ROLE", "1"),
        ])
        .with_migrations(app_migrations())
        .with_auth(|auth, _| {
            auth.session::<Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(csgt_utils::admin::routes::<User>);
        })
        .refresh_database()
}

/// The application, with the modules and permissions of [`SECTIONS`] seeded and roles 1 (god) and 2 (admin).
pub async fn serve() -> Application {
    let app = configure().create();
    app.scope(async || {
        seed_access().await;
        role(1, "God").await;
        role(2, "Admin").await;
    })
    .await;

    app
}

/// What `csgt_cancerbero::seed::all(SECTIONS)` writes, without its `TRUNCATE`s: they commit, which would end the
/// transaction that rolls each test back.
async fn seed_access() {
    use laravel::db::query;

    for section in SECTIONS {
        let (name, description) = (section.module, section.description);
        query!("INSERT INTO modules (name, description) VALUES ({name}, {description})")
            .insert()
            .await
            .expect("module inserts");
        for permission in section.module_permissions() {
            query!("INSERT INTO module_permissions (name) VALUES ({permission})")
                .insert()
                .await
                .expect("module permission inserts");
        }
    }
    for (name, parent, description) in [
        ("index", None, "Ver"),
        ("create", None, "Crear"),
        ("store", Some("create"), "Guardar"),
        ("edit", None, "Editar"),
        ("update", Some("edit"), "Actualizar"),
        ("destroy", None, "Borrar"),
        ("data", Some("index"), "Obtener datos"),
        ("detail", Some("edit"), "Obtener datos edición"),
        ("show", None, "Información"),
    ] {
        query!("INSERT INTO permissions (name, parent, description) VALUES ({name}, {parent}, {description})")
            .insert()
            .await
            .expect("permission inserts");
    }
}

pub async fn role(id: u64, name: &str) -> u64 {
    laravel::db::query!("INSERT INTO roles (id, name, description) VALUES ({id}, {name}, {name})")
        .insert()
        .await
        .expect("role inserts");

    id
}

/// A user with the given roles.
pub async fn user(name: &str, email: &str, roles: &[u64]) -> User {
    let user = laravel::model::create!(User {
        name,
        email,
        password: "password"
    })
    .await
    .expect("user creates");
    for role_id in roles {
        let user_id = user.id;
        laravel::db::query!("INSERT INTO user_roles (user_id, role_id) VALUES ({user_id}, {role_id})")
            .insert()
            .await
            .expect("user role inserts");
    }

    user
}

pub async fn grant(role_id: u64, permissions: &[&str]) {
    for &permission in permissions {
        laravel::db::query!(
            "INSERT INTO role_module_permissions (role_id, module_permission) VALUES ({role_id}, {permission})"
        )
        .insert()
        .await
        .expect("grant inserts");
    }
}

/// Every permission of the users and roles modules.
pub const ADMIN_PERMISSIONS: &[&str] = &[
    "catalogs.users.index",
    "catalogs.users.data",
    "catalogs.users.create",
    "catalogs.users.store",
    "catalogs.users.edit",
    "catalogs.users.detail",
    "catalogs.users.update",
    "catalogs.users.destroy",
    "catalogs.roles.index",
    "catalogs.roles.data",
    "catalogs.roles.create",
    "catalogs.roles.store",
    "catalogs.roles.edit",
    "catalogs.roles.detail",
    "catalogs.roles.update",
    "catalogs.roles.destroy",
];

/// An admin user (role 2 with every permission of the screens), and the application.
pub async fn serve_with_admin() -> (Application, User) {
    let app = serve().await;
    let admin = app
        .scope(async || {
            grant(2, ADMIN_PERMISSIONS).await;
            user("Ana Admin", "ana@example.com", &[2]).await
        })
        .await;

    (app, admin)
}

/// A user holding the god role, who also holds the admin permissions.
pub async fn god() -> User {
    grant(1, ADMIN_PERMISSIONS).await;
    user("Gus God", "sl@example.com.gt", &[1]).await
}

pub fn payload(extra: Value) -> Value {
    let mut base = json!({
        "name": "Nuevo Usuario",
        "email": "nuevo@example.com",
        "active": true,
        "role_ids": [2],
        "password": "secret-pass-1",
        "password_confirmation": "secret-pass-1",
    });
    base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());

    base
}
