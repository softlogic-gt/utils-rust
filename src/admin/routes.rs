use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::auth::{Authenticatable, Authenticate};
use laravel::prelude::*;

use super::{profile, roles, users};

/// Mounts the users, roles and profile screens; call it inside `routing.web(..)`.
///
/// `U` is the application's user type, the one its session guard logs in. The users and roles routes need the
/// permission of their module (`catalogs.users.edit`); the profile needs only a logged-in user.
pub fn routes<U: Authenticatable>(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        // The handlers are generic, so their paths name no module: each route declares its permission.
        macro_rules! guarded {
            ($method:ident, $uri:literal, $handler:expr, $permission:literal) => {
                route
                    .$method($uri, $handler)
                    .permission(Cancerbero::<U>::requires($permission));
            };
        }

        guarded!(get, "/catalogs/users", users::index::<U>, "catalogs.users.index");
        guarded!(post, "/catalogs/users/data", users::data::<U>, "catalogs.users.data");
        guarded!(get, "/catalogs/users/create", users::create, "catalogs.users.create");
        guarded!(post, "/catalogs/users", users::store::<U>, "catalogs.users.store");
        guarded!(
            get,
            "/catalogs/users/{id}/edit",
            users::edit::<U>,
            "catalogs.users.edit"
        );
        guarded!(
            get,
            "/catalogs/users/{id}/detail",
            users::detail::<U>,
            "catalogs.users.detail"
        );
        guarded!(put, "/catalogs/users/{id}", users::update::<U>, "catalogs.users.update");
        guarded!(
            patch,
            "/catalogs/users/{id}",
            users::update::<U>,
            "catalogs.users.update"
        );
        guarded!(
            delete,
            "/catalogs/users/{id}",
            users::destroy::<U>,
            "catalogs.users.destroy"
        );

        guarded!(get, "/catalogs/roles", roles::index::<U>, "catalogs.roles.index");
        guarded!(post, "/catalogs/roles/data", roles::data::<U>, "catalogs.roles.data");
        guarded!(get, "/catalogs/roles/create", roles::create, "catalogs.roles.create");
        guarded!(post, "/catalogs/roles", roles::store, "catalogs.roles.store");
        guarded!(
            get,
            "/catalogs/roles/{id}/edit",
            roles::edit::<U>,
            "catalogs.roles.edit"
        );
        guarded!(
            get,
            "/catalogs/roles/{id}/detail",
            roles::detail::<U>,
            "catalogs.roles.detail"
        );
        guarded!(put, "/catalogs/roles/{id}", roles::update::<U>, "catalogs.roles.update");
        guarded!(
            patch,
            "/catalogs/roles/{id}",
            roles::update::<U>,
            "catalogs.roles.update"
        );
        guarded!(
            delete,
            "/catalogs/roles/{id}",
            roles::destroy::<U>,
            "catalogs.roles.destroy"
        );

        route.get("/profile", profile::index);
        route.get("/profile/detail", profile::detail::<U>);
        route.post("/profile", profile::update::<U>);
    });
}
