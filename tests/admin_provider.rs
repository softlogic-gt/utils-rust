#![cfg(feature = "admin")]

mod admin;

use laravel::testing::prelude::*;

/// The files the command writes go to a scratch application directory.
fn scratch() -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!("csgt-admin-{}-{next}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();

    directory
}

#[laravel::test]
async fn admin_publish_copies_the_vue_components_and_keeps_edits() -> laravel::Result<()> {
    let base = scratch();
    let app = admin::configure()
        .with_envs([("APP_BASE_PATH", base.to_str().unwrap())])
        .create();

    app.command("admin:publish").await.assert_successful();
    let published = base.join("resources/js/vendor/csgt-admin");
    for file in ["UsersEdit.vue", "RolesEdit.vue", "RoleModule.vue", "Profile.vue"] {
        assert_eq!(
            std::fs::read_to_string(published.join(file)).unwrap(),
            std::fs::read_to_string(format!("{}/resources/js/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap(),
            "{file}"
        );
    }

    std::fs::write(published.join("Profile.vue"), "mine").unwrap();
    app.command("admin:publish").await.assert_successful();
    assert_eq!(std::fs::read_to_string(published.join("Profile.vue")).unwrap(), "mine");
    app.command("admin:publish --force").await.assert_successful();
    assert_ne!(std::fs::read_to_string(published.join("Profile.vue")).unwrap(), "mine");

    std::fs::remove_dir_all(base).ok();
    Ok(())
}

#[laravel::test]
async fn the_screens_are_for_logged_in_users_only() -> laravel::Result<()> {
    let app = admin::serve().await;

    for uri in [
        "/catalogs/users",
        "/catalogs/roles",
        "/profile",
        "/catalogs/users/1/detail",
    ] {
        let status = app.get(uri).await.status();
        assert!(status == 302 || status == 401, "{uri}: {status}");
    }

    Ok(())
}
