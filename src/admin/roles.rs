//! `RolesController`: the roles listing and the module-permission matrix.

use std::collections::{BTreeMap, BTreeSet};

use csgt_cancerbero::models::{Module, ModulePermission, Permission, Role, RoleModulePermission};
use csgt_crud::{Crud, Crumb, Field};
use laravel::db::{self, col};
use laravel::http::{Json, Request, Response};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::view::View;
use serde_json::{Value, json};

use super::access::{breadcrumb, crud_permissions, god_role, god_user_ids, is_god, page};
use super::user::AdminUser;

const MODULE: &str = "catalogs.roles";
const PATH: &str = "/catalogs/roles";
const USERS_PATH: &str = "/catalogs/users";

#[laravel::input]
#[validate(authenticated)]
struct SaveRole {
    #[validate(required.message("El nombre es requerido"), max_length(255))]
    name: String,
    #[validate(required.message("La descripción es requerida"), max_length(255))]
    description: String,
    #[serde(default)]
    #[validate(each(exists("module_permissions", "name")))]
    permissions: Vec<String>,
}

async fn crud<U: laravel::auth::Authenticatable>(request: &Request) -> laravel::Result<Crud<Role>> {
    let mut crud = Crud::new()
        .title("Roles")
        .module(MODULE)
        .permissions(crud_permissions::<U>(request, MODULE).await?)
        .breadcrumb([
            Crumb::new("Catálogos").icon("fa fa-book"),
            Crumb::new("Roles").icon("fa fa-key"),
        ])
        .field(Field::text("name").label("Nombre"))
        .field(Field::text("description").label("Descripción"))
        .field(
            Field::text("(SELECT COUNT(*) FROM user_roles WHERE role_id = roles.id) AS users_count")
                .label("Usuarios")
                .foreign(false)
                .editable(false)
                .class("text-end"),
        );

    if !is_god::<U>(request).await? {
        crud = crud.filter(col("id").ne(god_role()));
    }

    Ok(crud)
}

/// A role the caller may see: the god role does not exist for anyone else.
async fn visible(id: u64, god: bool) -> laravel::Result<Role> {
    if !god && id == god_role() {
        laravel::abort!(404);
    }

    Role::find(id).await?.or_abort(404)
}

async fn save_permissions(role_id: u64, permissions: &[String]) -> laravel::Result<()> {
    RoleModulePermission::query()
        .filter(RoleModulePermission::role_id.eq(role_id))
        .delete()
        .await?;

    let distinct: BTreeSet<&String> = permissions.iter().collect();
    for module_permission in distinct {
        create!(RoleModulePermission {
            role_id,
            module_permission: module_permission.as_str(),
        })
        .await?;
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
        "Roles",
        &breadcrumb("Catálogos", "Roles", PATH, "Rol"),
        "admin-roles-edit",
        json!({ "id": id, "path": PATH, "userpath": USERS_PATH }),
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

/// The role, every module with its permissions marked as held or not, and the active users that have the role.
pub async fn detail<U: laravel::auth::Authenticatable>(
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let god = is_god::<U>(&request).await?;
    let (role, held) = if id == 0 {
        (json!({ "name": null, "description": null }), BTreeSet::new())
    } else {
        let role = visible(id, god).await?;
        let held = RoleModulePermission::query()
            .filter(RoleModulePermission::role_id.eq(id))
            .get()
            .await?
            .into_iter()
            .map(|granted| granted.module_permission)
            .collect();

        (json!({ "name": role.name, "description": role.description }), held)
    };

    let descriptions: BTreeMap<String, String> = Permission::query()
        .get()
        .await?
        .into_iter()
        .map(|permission| (permission.name, permission.description))
        .collect();
    let module_permissions = ModulePermission::query().order_by(ModulePermission::name).get().await?;
    let modules: Vec<Value> = Module::query()
        .order_by(Module::name)
        .get()
        .await?
        .iter()
        .map(|module| {
            let permissions: Vec<Value> = module_permissions
                .iter()
                .filter(|permission| permission.module() == module.name)
                .map(|permission| {
                    json!({
                        "name": permission.name,
                        "description": descriptions.get(permission.permission()),
                        "enabled": held.contains(&permission.name),
                    })
                })
                .collect();

            json!({ "name": module.name, "description": module.description, "modulepermissions": permissions })
        })
        .collect();

    let mut members = AdminUser::query()
        .filter(AdminUser::active.eq(true))
        .filter(AdminUser::id.is_in(role_user_ids(id).await?))
        .order_by(AdminUser::name);
    if !god {
        members = members.filter(AdminUser::id.is_not_in(god_user_ids().await?));
    }
    let users: Vec<Value> = members
        .get()
        .await?
        .iter()
        .map(|user| json!({ "id": user.id, "name": user.name }))
        .collect();

    Ok(Json(json!({ "role": role, "users": users, "modules": modules })))
}

async fn role_user_ids(role_id: u64) -> laravel::Result<Vec<u64>> {
    let rows = db::query!("SELECT user_id FROM user_roles WHERE role_id = {role_id}")
        .select()
        .await?;

    rows.iter().map(|row| row.try_get::<u64>("user_id")).collect()
}

pub async fn store(request: Request) -> laravel::Result<Json<&'static str>> {
    let form: SaveRole = request.validate().await?;

    db::transaction(async |_| {
        let role = create!(Role {
            name: &form.name,
            description: &form.description,
        })
        .await?;

        save_permissions(role.id, &form.permissions).await
    })
    .await?;
    csgt_cancerbero::invalidate_menus().await?;

    Ok(Json("ok"))
}

pub async fn update<U: laravel::auth::Authenticatable>(
    Params(id): Params<u64>,
    request: Request,
) -> laravel::Result<Json<&'static str>> {
    let mut role = visible(id, is_god::<U>(&request).await?).await?;
    let form: SaveRole = request.validate().await?;

    db::transaction(async |_| {
        update!(role {
            name: &form.name,
            description: &form.description
        })
        .await?;

        save_permissions(id, &form.permissions).await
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
    if id == god_role() {
        return Err(laravel::abort_with(403, "El rol god no se puede eliminar"));
    }
    if !role_user_ids(id).await?.is_empty() {
        return Err(laravel::abort_with(422, "El rol tiene usuarios asignados"));
    }

    let crud = crud::<U>(&request).await?;
    let response = db::transaction(async |_| {
        RoleModulePermission::query()
            .filter(RoleModulePermission::role_id.eq(id))
            .delete()
            .await?;

        crud.destroy(&request, &id.to_string()).await
    })
    .await?;
    csgt_cancerbero::invalidate_menus().await?;

    Ok(response)
}
