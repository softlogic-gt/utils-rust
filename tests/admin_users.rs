#![cfg(feature = "admin")]

mod admin;

use admin::{god, payload, serve_with_admin, user};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn menu_version() -> i64 {
    laravel::cache::get::<i64>("csgt-cancerbero:menu-version")
        .await
        .unwrap()
        .unwrap_or(0)
}

async fn role_ids(user_id: u64) -> Vec<u64> {
    let rows = laravel::db::query!("SELECT role_id FROM user_roles WHERE user_id = {user_id} ORDER BY role_id")
        .select()
        .await
        .unwrap();

    rows.iter().map(|row| row.try_get::<u64>("role_id").unwrap()).collect()
}

async fn exists(email: &str) -> bool {
    User::query()
        .filter(User::email.eq(email))
        .first()
        .await
        .unwrap()
        .is_some()
}

#[laravel::test]
async fn a_user_without_the_permission_gets_401_naming_it() -> laravel::Result<()> {
    let (app, _) = serve_with_admin().await;
    let plain = app.scope(async || user("Pepe", "pepe@example.com", &[]).await).await;

    let response = app.get("/catalogs/users").acting_as(&plain).await;
    response.assert_status(401);
    let response = app
        .post("/catalogs/users")
        .acting_as(&plain)
        .json(payload(json!({})))
        .await;
    response.assert_status(401);
    assert!(response.text().contains("Missing permission (catalogs.users.store)"));

    Ok(())
}

#[laravel::test]
async fn the_listing_hides_god_users_from_everyone_but_god() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let god = app.scope(async || god().await).await;
    app.scope(async || user("Visible", "visible@example.com", &[2]).await)
        .await;

    app.get("/catalogs/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("crud-index");
    let rows = app
        .post("/catalogs/users/data")
        .acting_as(&admin)
        .json(json!({"draw": 1, "start": 0, "length": 50}))
        .await
        .text();
    assert!(rows.contains("visible@example.com"));
    assert!(!rows.contains(&god.email), "the god user is hidden");

    let rows = app
        .post("/catalogs/users/data")
        .acting_as(&god)
        .json(json!({"draw": 1, "start": 0, "length": 50}))
        .await
        .text();
    assert!(rows.contains(&god.email), "god sees everyone");
    assert!(!rows.contains("password"), "no hash in the listing");

    Ok(())
}

#[laravel::test]
async fn the_form_is_a_page_that_loads_its_data_as_json() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let other = app
        .scope(async || user("{{ 7*7 }}", "braces@example.com", &[2]).await)
        .await;

    let page = app
        .get("/catalogs/users/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .text();
    assert!(page.contains("admin-users-edit"));
    assert!(page.contains("/catalogs/users"));

    let detail = app
        .get("/catalogs/users/0/detail")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(
        detail["user"],
        json!({"name": null, "email": null, "active": true, "role_ids": []})
    );
    let names: Vec<&str> = detail["roles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Admin"], "the god role is not offered to a non-god");

    let page = app
        .get(format!("/catalogs/users/{}/edit", other.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .text();
    assert!(!page.contains("7*7"), "values never reach the page: they load as JSON");
    let detail = app
        .get(format!("/catalogs/users/{}/detail", other.id))
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(detail["user"]["name"], "{{ 7*7 }}");
    assert_eq!(detail["user"]["role_ids"], json!([2]));
    assert!(!detail.to_string().contains("password"));

    let god = app.scope(async || god().await).await;
    let detail = app.get("/catalogs/users/0/detail").acting_as(&god).await.json();
    assert_eq!(detail["roles"].as_array().unwrap().len(), 2, "god sees every role");

    Ok(())
}

#[laravel::test]
async fn store_creates_the_user_with_a_hashed_password_and_its_roles() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let before = app.scope(menu_version).await;

    let response = app
        .post("/catalogs/users")
        .acting_as(&admin)
        .json(payload(json!({})))
        .await;
    response.assert_ok();
    assert_eq!(response.json(), json!("ok"));

    app.scope(async || {
        let created = User::query()
            .filter(User::email.eq("nuevo@example.com"))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(created.name, "Nuevo Usuario");
        assert!(laravel::hash::check("secret-pass-1", &created.password).await);
        assert_ne!(created.password.clone().into_string(), "secret-pass-1");
        assert_eq!(role_ids(created.id).await, [2]);
        assert!(menu_version().await > before, "menus are invalidated");
    })
    .await;

    Ok(())
}

#[laravel::test]
async fn store_validates_in_spanish() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;

    let response = app
        .post("/catalogs/users")
        .acting_as(&admin)
        .json(json!({"name": "", "email": "", "active": true, "role_ids": []}))
        .await;
    response.assert_status(422);
    let errors = &response.json()["errors"];
    assert_eq!(errors["name"][0], "El nombre es requerido");
    assert_eq!(errors["email"][0], "El email es requerido");
    assert_eq!(errors["role_ids"][0], "Al menos debe seleccionar un rol");
    assert_eq!(errors["password"][0], "La password es requerida");

    let response = app
        .post("/catalogs/users")
        .acting_as(&admin)
        .json(payload(json!({"password_confirmation": "different"})))
        .await;
    assert_eq!(response.json()["errors"]["password"][0], "Las passwords no concuerdan");

    let response = app
        .post("/catalogs/users")
        .acting_as(&admin)
        .json(payload(json!({"email": "ana@example.com"})))
        .await;
    response.assert_status(422);
    assert!(response.json()["errors"]["email"].is_array(), "the email is unique");

    Ok(())
}

#[laravel::test]
async fn update_changes_the_password_only_when_asked() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let target = app.scope(async || user("Beto", "beto@example.com", &[2]).await).await;
    let uri = format!("/catalogs/users/{}", target.id);

    let keep = json!({"name": "Beto B", "email": "beto@example.com", "active": false, "role_ids": [2], "change_password": false, "password": "ignored-pass-1", "password_confirmation": "ignored-pass-1"});
    app.patch(&uri).acting_as(&admin).json(keep).await.assert_ok();
    app.scope(async || {
        let saved = User::find(target.id).await.unwrap().unwrap();
        assert_eq!(saved.name, "Beto B");
        assert!(
            laravel::hash::check("password", &saved.password).await,
            "the password stays"
        );
        let id = target.id;
        let active = laravel::db::query!("SELECT active FROM users WHERE id = {id}")
            .scalar::<bool>()
            .await
            .unwrap();
        assert_eq!(active, Some(false));
    })
    .await;

    let change = json!({"name": "Beto B", "email": "beto@example.com", "active": true, "role_ids": [2], "change_password": true, "password": "brand-new-pass-1", "password_confirmation": "brand-new-pass-1"});
    app.put(&uri).acting_as(&admin).json(change).await.assert_ok();
    app.scope(async || {
        let saved = User::find(target.id).await.unwrap().unwrap();
        assert!(laravel::hash::check("brand-new-pass-1", &saved.password).await);
    })
    .await;

    let missing = json!({"name": "Beto B", "email": "beto@example.com", "active": true, "role_ids": [2], "change_password": true});
    let response = app.put(&uri).acting_as(&admin).json(missing).await;
    assert_eq!(response.json()["errors"]["password"][0], "La password es requerida");

    let own_email =
        json!({"name": "Beto", "email": "ana@example.com", "active": true, "role_ids": [2], "change_password": false});
    app.put(&uri).acting_as(&admin).json(own_email).await.assert_status(422);

    Ok(())
}

#[laravel::test]
async fn the_god_role_is_assignable_only_by_god() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let god = app.scope(async || god().await).await;

    let response = app
        .post("/catalogs/users")
        .acting_as(&admin)
        .json(payload(json!({"role_ids": [1, 2]})))
        .await;
    response.assert_status(422);
    assert!(response.json()["errors"]["role_ids"].is_array());
    assert!(!app.scope(|| exists("nuevo@example.com")).await);

    app.post("/catalogs/users")
        .acting_as(&god)
        .json(payload(json!({"role_ids": [1, 2]})))
        .await
        .assert_ok();
    app.scope(async || {
        let created = User::query()
            .filter(User::email.eq("nuevo@example.com"))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(role_ids(created.id).await, [1, 2]);
    })
    .await;

    Ok(())
}

#[laravel::test]
async fn nobody_deactivates_or_demotes_themselves() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let uri = format!("/catalogs/users/{}", admin.id);
    let own = |extra: Value| {
        let mut body = json!({"name": "Ana Admin", "email": "ana@example.com", "active": true, "role_ids": [2], "change_password": false});
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        body
    };

    let response = app
        .put(&uri)
        .acting_as(&admin)
        .json(own(json!({"active": false})))
        .await;
    response.assert_status(422);
    assert!(response.json()["errors"]["active"].is_array());

    app.scope(|| async { role(3, "Other").await }).await;
    let response = app
        .put(&uri)
        .acting_as(&admin)
        .json(own(json!({"role_ids": [3]})))
        .await;
    response.assert_status(422);
    assert!(response.json()["errors"]["role_ids"].is_array());
    app.scope(async || assert_eq!(role_ids(admin.id).await, [2])).await;

    app.put(&uri)
        .acting_as(&admin)
        .json(own(json!({"name": "Ana Renamed", "role_ids": [2, 3]})))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_user_holding_the_god_role_does_not_exist_for_others() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let god = app.scope(async || god().await).await;
    let uri = format!("/catalogs/users/{}", god.id);

    app.get(format!("{uri}/detail"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.get(format!("{uri}/edit"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.put(&uri)
        .acting_as(&admin)
        .json(payload(json!({"change_password": false})))
        .await
        .assert_not_found();
    app.delete(&uri).acting_as(&admin).await.assert_not_found();
    app.get(format!("{uri}/detail")).acting_as(&god).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn destroy_removes_the_user_but_never_yourself() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let target = app.scope(async || user("Beto", "beto@example.com", &[2]).await).await;
    let before = app.scope(menu_version).await;

    app.delete(format!("/catalogs/users/{}", admin.id))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_status(403);
    app.delete(format!("/catalogs/users/{}", target.id))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_ok();
    app.scope(async || {
        assert!(User::find(target.id).await.unwrap().is_none());
        assert!(role_ids(target.id).await.is_empty());
        assert!(menu_version().await > before);
    })
    .await;

    let plain = app.scope(async || user("Pepe", "pepe@example.com", &[]).await).await;
    app.delete(format!("/catalogs/users/{}", admin.id))
        .acting_as(&plain)
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test]
async fn a_name_with_vue_delimiters_round_trips_through_edit_and_update() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;

    app.post("/catalogs/users")
        .acting_as(&admin)
        .json(payload(json!({"name": "{{ constructor }} <b>x</b> {{{{ y }}}}"})))
        .await
        .assert_ok();
    let id = app
        .scope(async || {
            User::query()
                .filter(User::email.eq("nuevo@example.com"))
                .first()
                .await
                .unwrap()
                .unwrap()
                .id
        })
        .await;

    let detail = app
        .get(format!("/catalogs/users/{id}/detail"))
        .acting_as(&admin)
        .await
        .json();
    let name = detail["user"]["name"].clone();
    assert_eq!(name, "{{ constructor }} <b>x</b> {{{{ y }}}}");

    let mut body = detail["user"].clone();
    body["change_password"] = json!(false);
    app.put(format!("/catalogs/users/{id}"))
        .acting_as(&admin)
        .json(body)
        .await
        .assert_ok();
    let again = app
        .get(format!("/catalogs/users/{id}/detail"))
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(
        again["user"]["name"], name,
        "edit then update leaves the name unchanged"
    );

    Ok(())
}
use admin::{User, role};
