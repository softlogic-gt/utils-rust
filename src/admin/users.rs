//! `UsersController`: the users listing and its form.

use csgt_crud::{Crud, Crumb, Field};
use laravel::db::{self, col};
use laravel::hash::Password;
use laravel::http::{IntoResponse, Json, Request, Response};
use laravel::model::create;
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::validation::invalid;
use laravel::view::View;
use serde_json::{Value, json};

use super::access::{breadcrumb, crud_permissions, current_id, god_role, god_user_ids, holds_god, is_god, page};
use super::user::AdminUser;
use csgt_cancerbero::models::{Role, UserRole};

const MODULE: &str = "catalogs.users";
const PATH: &str = "/catalogs/users";

#[laravel::input]
#[validate(authenticated)]
struct StoreUser {
    #[validate(required.message("El nombre es requerido"), max_length(255))]
    name: String,
    #[validate(
        required.message("El email es requerido"),
        email,
        max_length(255),
        unique(AdminUser::email)
    )]
    email: String,
    active: Option<bool>,
    #[validate(required.message("Al menos debe seleccionar un rol"), each(exists("roles", "id")))]
    role_ids: Vec<u64>,
    #[validate(
        required.message("La password es requerida"),
        password,
        confirmed.message("Las passwords no concuerdan")
    )]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
struct UpdateUser {
    #[validate(required.message("El nombre es requerido"), max_length(255))]
    name: String,
    #[validate(
        required.message("El email es requerido"),
        email,
        max_length(255),
        unique(AdminUser::email, ignore = route("id"))
    )]
    email: String,
    active: Option<bool>,
    #[validate(required.message("Al menos debe seleccionar un rol"), each(exists("roles", "id")))]
    role_ids: Vec<u64>,
    #[serde(default)]
    change_password: bool,
    #[validate(
        required_if(change_password, true).message("La password es requerida"),
        password,
        confirmed.message("Las passwords no concuerdan")
    )]
    password: Option<Password>,
}

async fn crud<U: laravel::auth::Authenticatable>(request: &Request) -> laravel::Result<Crud<AdminUser>> {
    let mut crud = Crud::new()
        .title("Usuarios")
        .module(MODULE)
        .permissions(crud_permissions::<U>(request, MODULE).await?)
        .breadcrumb([
            Crumb::new("Catálogos").icon("fa fa-book"),
            Crumb::new("Usuarios").icon("fa fa-user"),
        ])
        .field(Field::text("name").label("Nombre"))
        .field(Field::text("email").label("Email"))
        .field(Field::datetime("created_at").label("Creado"))
        .field(Field::boolean("active").label("Activo"));

    if !is_god::<U>(request).await? {
        crud = crud.filter(col("id").is_not_in(god_user_ids().await?));
    }

    Ok(crud)
}

/// A user the caller may see: the ones that hold the god role do not exist for anyone else.
async fn visible(id: u64, god: bool) -> laravel::Result<AdminUser> {
    let user = AdminUser::find(id).await?.or_abort(404)?;
    if !god && holds_god(id).await? {
        laravel::abort!(404);
    }

    Ok(user)
}

async fn role_ids_of(user_id: u64) -> laravel::Result<Vec<u64>> {
    let rows = db::query!("SELECT role_id FROM user_roles WHERE user_id = {user_id} ORDER BY role_id")
        .select()
        .await?;

    rows.iter().map(|row| row.try_get::<u64>("role_id")).collect()
}

fn check_god_role(role_ids: &[u64], god: bool) -> laravel::Result<()> {
    if !god && role_ids.contains(&god_role()) {
        invalid!(role_ids => "Solo un usuario god puede asignar el rol god");
    }

    Ok(())
}

async fn sync_roles(user_id: u64, role_ids: &[u64]) -> laravel::Result<()> {
    db::query!("DELETE FROM user_roles WHERE user_id = {user_id}")
        .statement()
        .await?;
    for &role_id in role_ids {
        create!(UserRole { user_id, role_id }).await?;
    }

    Ok(())
}

pub async fn index<U: laravel::auth::Authenticatable>(request: Request) -> laravel::Result<Response> {
    crud::<U>(&request).await?.index(&request).await
}

pub async fn data<U: laravel::auth::Authenticatable>(request: Request) -> laravel::Result<Response> {
    crud::<U>(&request).await?.data(&request).await
}

fn form(id: u64) -> View {
    page(
        "Usuarios",
        &breadcrumb("Catálogos", "Usuarios", PATH, "Usuario"),
        "admin-users-edit",
        json!({ "id": id, "path": PATH }),
    )
}

pub async fn create() -> View {
    form(0)
}

pub async fn edit<U: laravel::auth::Authenticatable>(
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<View> {
    visible(id, is_god::<U>(&request).await?).await?;

    Ok(form(id))
}

/// The user and the roles to choose from, as JSON: the form loads it, so nothing the user typed is ever printed.
pub async fn detail<U: laravel::auth::Authenticatable>(
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let god = is_god::<U>(&request).await?;
    let user = if id == 0 {
        json!({ "name": null, "email": null, "active": true, "role_ids": [] })
    } else {
        let user = visible(id, god).await?;
        json!({ "name": user.name, "email": user.email, "active": user.active, "role_ids": role_ids_of(id).await? })
    };

    let mut roles = Role::query().order_by(Role::name);
    if !god {
        roles = roles.filter(Role::id.ne(god_role()));
    }
    let roles: Vec<Value> = roles
        .get()
        .await?
        .iter()
        .map(|role| json!({ "id": role.id, "name": role.name }))
        .collect();

    Ok(Json(json!({ "user": user, "roles": roles })))
}

pub async fn store<U: laravel::auth::Authenticatable>(request: Request) -> laravel::Result<Json<&'static str>> {
    let form: StoreUser = request.validate().await?;
    check_god_role(&form.role_ids, is_god::<U>(&request).await?)?;

    db::transaction(async |_| {
        let user = create!(AdminUser {
            name: &form.name,
            email: &form.email,
            active: form.active.unwrap_or(true),
            password: &form.password,
        })
        .await?;

        sync_roles(user.id, &form.role_ids).await
    })
    .await?;
    csgt_cancerbero::invalidate_menus().await?;

    Ok(Json("ok"))
}

pub async fn update<U: laravel::auth::Authenticatable>(
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Json<&'static str>> {
    let god = is_god::<U>(&request).await?;
    let mut user = visible(id, god).await?;
    let form: UpdateUser = request.validate().await?;
    check_god_role(&form.role_ids, god)?;

    let active = form.active.unwrap_or(true);
    if current_id::<U>(&request).await? == id {
        if !active {
            invalid!(active => "No puedes desactivarte a ti mismo");
        }
        if role_ids_of(id).await?.iter().any(|role| !form.role_ids.contains(role)) {
            invalid!(role_ids => "No puedes quitarte roles a ti mismo");
        }
    }

    db::transaction(async |_| {
        let mut change = user.update().name(&form.name).email(&form.email).active(active);
        if let (true, Some(password)) = (form.change_password, &form.password) {
            change = change.password(password);
        }
        change.await?;

        sync_roles(id, &form.role_ids).await
    })
    .await?;
    csgt_cancerbero::invalidate_menus().await?;

    Ok(Json("ok"))
}

pub async fn destroy<U: laravel::auth::Authenticatable>(
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Response> {
    visible(id, is_god::<U>(&request).await?).await?;
    if current_id::<U>(&request).await? == id {
        return Err(laravel::abort_with(403, "No puedes eliminarte a ti mismo"));
    }

    let response = crud::<U>(&request).await?.destroy(&request, &id.to_string()).await?;
    csgt_cancerbero::invalidate_menus().await?;

    Ok(response.into_response())
}
