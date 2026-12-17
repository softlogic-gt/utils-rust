//! What the users and roles screens share: who the caller is, who may be seen, and the page they mount.

use csgt_cancerbero::{Cancerbero, CancerberoConfig};
use laravel::auth::Authenticatable;
use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::view::{View, view};
use serde_json::Value;

use crate::admin::config::AdminConfig;

/// The id of the logged-in user, who the routes guarantee exists.
pub(crate) async fn current_id<U: Authenticatable>(request: &Request) -> laravel::Result<u64> {
    let user = request.user::<U>().await?.or_abort(401)?;

    serde_json::to_value(user.auth_id())?
        .as_u64()
        .ok_or_else(|| laravel::abort_with(500, "csgt-utils needs numeric user ids"))
}

pub(crate) fn god_role() -> u64 {
    laravel::config().section::<CancerberoConfig>().god_role
}

pub(crate) async fn is_god<U: Authenticatable>(request: &Request) -> laravel::Result<bool> {
    Cancerbero::<U>::is_god(request).await
}

/// Whether a user holds the god role.
pub(crate) async fn holds_god(user_id: u64) -> laravel::Result<bool> {
    let god = god_role();

    Ok(
        db::query!("SELECT 1 FROM user_roles WHERE user_id = {user_id} AND role_id = {god} LIMIT 1")
            .select_one()
            .await?
            .is_some(),
    )
}

/// The ids of the users that hold the god role.
pub(crate) async fn god_user_ids() -> laravel::Result<Vec<u64>> {
    let god = god_role();
    let rows = db::query!("SELECT user_id FROM user_roles WHERE role_id = {god}")
        .select()
        .await?;

    rows.iter().map(|row| row.try_get::<u64>("user_id")).collect()
}

/// The buttons of the CRUD listing, from what the roles of the logged-in user grant.
pub(crate) async fn crud_permissions<U: Authenticatable>(
    request: &Request,
    module: &str,
) -> laravel::Result<csgt_crud::CrudPermissions> {
    let granted = Cancerbero::<U>::crud_permissions(request, module).await?;

    Ok(csgt_crud::CrudPermissions {
        create: granted.create,
        update: granted.update,
        destroy: granted.destroy,
    })
}

/// A screen: a Vue component that loads its own data, inside the application's layout.
pub(crate) fn page(title: &str, breadcrumb: &str, component: &str, props: Value) -> View {
    let layout = laravel::config().section::<AdminConfig>().layout.clone();

    view(
        "csgt_admin::component",
        data! { layout, title, breadcrumb, component, props },
    )
}

/// The breadcrumb of a form page: a section, the list it belongs to and the form.
pub(crate) fn breadcrumb(section: &str, list: &str, list_url: &str, form: &str) -> String {
    format!(
        "<ol class=\"breadcrumb float-sm-right float-sm-end\"><li class=\"breadcrumb-item\">{section}</li>\
         <li class=\"breadcrumb-item\"><a href=\"{list_url}\">{list}</a></li>\
         <li class=\"breadcrumb-item active\">{form}</li></ol>"
    )
}
