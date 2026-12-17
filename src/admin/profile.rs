//! `ProfileController`: the logged-in user's name, email and password.

use laravel::hash::Password;
use laravel::http::{Json, Request};
use laravel::prelude::*;
use laravel::view::View;
use serde_json::{Value, json};

use super::access::{current_id, page};
use super::user::AdminUser;

const PATH: &str = "/profile";

#[laravel::input]
#[validate(authenticated)]
struct UpdateProfile {
    #[validate(required.message("El nombre es requerido"), max_length(255))]
    name: String,
    #[validate(
        required.message("El email es requerido"),
        email,
        max_length(255),
        unique(AdminUser::email, ignore = user)
    )]
    email: String,
    #[serde(default)]
    change_password: bool,
    #[validate(required_if(change_password, true), current_password)]
    current_password: Option<Password>,
    #[validate(
        required_if(change_password, true).message("La password es requerida"),
        password,
        confirmed.message("Las passwords no concuerdan")
    )]
    password: Option<Password>,
}

pub async fn index() -> View {
    page(
        "Perfil",
        "<ol class=\"breadcrumb float-sm-right float-sm-end\"><li class=\"breadcrumb-item active\">Perfil</li></ol>",
        "admin-profile",
        json!({ "path": PATH }),
    )
}

pub async fn detail<U: laravel::auth::Authenticatable>(request: Request) -> laravel::Result<Json<Value>> {
    let user = AdminUser::find(current_id::<U>(&request).await?).await?.or_abort(404)?;

    Ok(Json(json!({ "name": user.name, "email": user.email })))
}

pub async fn update<U: laravel::auth::Authenticatable>(request: Request) -> laravel::Result<Json<&'static str>> {
    let form: UpdateProfile = request.validate().await?;
    let mut user = AdminUser::find(current_id::<U>(&request).await?).await?.or_abort(404)?;

    let mut change = user.update().name(&form.name).email(&form.email);
    if let (true, Some(password)) = (form.change_password, &form.password) {
        change = change.password(password);
    }
    change.await?;

    Ok(Json("ok"))
}
