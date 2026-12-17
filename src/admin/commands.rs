//! `admin:publish`.

use std::fs;

use laravel::console::{Console, command};

/// The Vue components the package ships, as the app compiles them.
const ASSETS: [(&str, &str); 4] = [
    ("UsersEdit.vue", include_str!("../../resources/js/UsersEdit.vue")),
    ("RolesEdit.vue", include_str!("../../resources/js/RolesEdit.vue")),
    ("RoleModule.vue", include_str!("../../resources/js/RoleModule.vue")),
    ("Profile.vue", include_str!("../../resources/js/Profile.vue")),
];

/// Where `admin:publish` writes, relative to the application.
const PUBLISH_DIR: &str = "resources/js/vendor/csgt-admin";

/// Copy the Vue components into `resources/js/vendor/csgt-admin`.
#[command("admin:publish")]
pub async fn publish(
    /// Replace the files if they exist.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let directory = laravel::config().app.base_path.join(PUBLISH_DIR);
    fs::create_dir_all(&directory)?;

    for (file, source) in ASSETS {
        let path = directory.join(file);
        if path.exists() && !force {
            console.warn(format!("{} exists; skipped (--force replaces it).", path.display()));
            continue;
        }
        fs::write(&path, source)?;
        console.success(format!("Wrote {}.", path.display()));
    }
    console.info(
        "Register them in resources/js/app.js: app.component('admin-users-edit', UsersEdit); \
         app.component('admin-roles-edit', RolesEdit); app.component('admin-profile', Profile);",
    );

    Ok(0)
}
