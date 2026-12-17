#![cfg(feature = "admin")]

mod admin;

use admin::{god, role, serve_with_admin, user};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn granted(role_id: u64) -> Vec<String> {
    let rows = laravel::db::query!(
        "SELECT module_permission FROM role_module_permissions WHERE role_id = {role_id} ORDER BY module_permission"
    )
    .select()
    .await
    .unwrap();

    rows.iter()
        .map(|row| row.try_get::<String>("module_permission").unwrap())
        .collect()
}

async fn menu_version() -> i64 {
    laravel::cache::get::<i64>("csgt-cancerbero:menu-version")
        .await
        .unwrap()
        .unwrap_or(0)
}

fn enabled(detail: &Value) -> Vec<String> {
    let mut names = Vec::new();
    for module in detail["modules"].as_array().unwrap() {
        for permission in module["modulepermissions"].as_array().unwrap() {
            if permission["enabled"] == true {
                names.push(permission["name"].as_str().unwrap().to_owned());
            }
        }
    }
    names.sort();

    names
}

#[laravel::test]
async fn the_detail_lists_every_module_permission_with_what_the_role_holds() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    app.scope(async || {
        admin::grant(2, &["reports.sales.index"]).await;
        user("Member", "member@example.com", &[2]).await;
        let inactive = user("Gone", "gone@example.com", &[2]).await;
        laravel::db::query!("UPDATE users SET active = 0 WHERE id = {inactive.id}")
            .update()
            .await
            .unwrap();
    })
    .await;

    let page = app
        .get("/catalogs/roles/2/edit")
        .acting_as(&admin)
        .await
        .assert_ok()
        .text();
    assert!(page.contains("admin-roles-edit"));

    let detail = app
        .get("/catalogs/roles/2/detail")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(detail["role"]["name"], "Admin");
    let modules: Vec<&str> = detail["modules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        modules,
        ["catalogs.roles", "catalogs.users", "reports.sales"],
        "ordered by name"
    );
    let sales = &detail["modules"][2];
    assert_eq!(sales["description"], "Reportes - Ventas");
    assert_eq!(
        sales["modulepermissions"],
        json!([{"name": "reports.sales.index", "description": "Ver", "enabled": true}])
    );
    assert!(enabled(&detail).contains(&"catalogs.users.edit".to_owned()));
    let users: Vec<&str> = detail["users"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["name"].as_str().unwrap())
        .collect();
    assert_eq!(users, ["Ana Admin", "Member"], "active users with the role");

    let blank = app.get("/catalogs/roles/0/detail").acting_as(&admin).await.json();
    assert_eq!(blank["role"], json!({"name": null, "description": null}));
    assert!(enabled(&blank).is_empty());
    assert_eq!(blank["users"], json!([]));

    Ok(())
}

#[laravel::test]
async fn store_creates_a_role_with_the_enabled_permissions_and_invalidates_menus() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let before = app.scope(menu_version).await;

    let body = json!({"name": "Ventas", "description": "Equipo de ventas", "permissions": ["reports.sales.index", "catalogs.users.index"]});
    app.post("/catalogs/roles")
        .acting_as(&admin)
        .json(body)
        .await
        .assert_ok();

    app.scope(async || {
        let id = laravel::db::query!("SELECT id FROM roles WHERE name = 'Ventas'")
            .scalar::<u64>()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(granted(id).await, ["catalogs.users.index", "reports.sales.index"]);
        assert!(menu_version().await > before);
    })
    .await;

    Ok(())
}

#[laravel::test]
async fn store_validates_in_spanish_and_rejects_unknown_permissions() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;

    let response = app
        .post("/catalogs/roles")
        .acting_as(&admin)
        .json(json!({"name": "", "description": "", "permissions": []}))
        .await;
    response.assert_status(422);
    let errors = &response.json()["errors"];
    assert_eq!(errors["name"][0], "El nombre es requerido");
    assert_eq!(errors["description"][0], "La descripción es requerida");

    let body = json!({"name": "X", "description": "X", "permissions": ["nope.nothing.index"]});
    let response = app.post("/catalogs/roles").acting_as(&admin).json(body).await;
    response.assert_status(422);
    assert!(response.json()["errors"]["permissions.0"].is_array());

    Ok(())
}

#[laravel::test]
async fn update_replaces_the_permissions() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let before = app.scope(menu_version).await;

    let body = json!({"name": "Admin 2", "description": "Renamed", "permissions": ["reports.sales.index"]});
    app.patch("/catalogs/roles/2")
        .acting_as(&admin)
        .json(body)
        .await
        .assert_ok();

    app.scope(async || {
        assert_eq!(granted(2).await, ["reports.sales.index"]);
        let name = laravel::db::query!("SELECT name FROM roles WHERE id = 2")
            .scalar::<String>()
            .await
            .unwrap();
        assert_eq!(name.as_deref(), Some("Admin 2"));
        assert!(menu_version().await > before);
    })
    .await;

    Ok(())
}

#[laravel::test]
async fn the_god_role_is_invisible_to_others_and_can_never_be_deleted() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let god = app.scope(async || god().await).await;
    let body = json!({"name": "Hacked", "description": "x", "permissions": admin::ADMIN_PERMISSIONS});

    let rows = app
        .post("/catalogs/roles/data")
        .acting_as(&admin)
        .json(json!({"draw": 1, "start": 0, "length": 50}))
        .await
        .text();
    assert!(rows.contains("Admin") && !rows.contains("God"));
    let rows = app
        .post("/catalogs/roles/data")
        .acting_as(&god)
        .json(json!({"draw": 1, "start": 0, "length": 50}))
        .await
        .text();
    assert!(rows.contains("God"));

    app.get("/catalogs/roles/1/detail")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.get("/catalogs/roles/1/edit")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.put("/catalogs/roles/1")
        .acting_as(&admin)
        .json(body.clone())
        .await
        .assert_not_found();
    app.delete("/catalogs/roles/1")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_not_found();

    app.put("/catalogs/roles/1")
        .acting_as(&god)
        .json(body)
        .await
        .assert_ok();
    app.delete("/catalogs/roles/1")
        .acting_as(&god)
        .json(json!({}))
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn destroy_deletes_an_unused_role_and_refuses_one_with_users() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    app.scope(async || {
        role(3, "Spare").await;
        admin::grant(3, &["reports.sales.index"]).await;
    })
    .await;
    let before = app.scope(menu_version).await;

    app.delete("/catalogs/roles/2")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_status(422);
    app.scope(async || assert!(!granted(2).await.is_empty())).await;

    app.delete("/catalogs/roles/3")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_ok();
    app.scope(async || {
        assert!(granted(3).await.is_empty());
        let left = laravel::db::query!("SELECT id FROM roles WHERE id = 3")
            .select_one()
            .await
            .unwrap();
        assert!(left.is_none());
        assert!(menu_version().await > before);
    })
    .await;

    Ok(())
}

#[laravel::test]
async fn a_role_name_with_vue_delimiters_round_trips() -> laravel::Result<()> {
    let (app, admin) = serve_with_admin().await;
    let body = json!({"name": "{{ x }}", "description": "{{ y }}", "permissions": []});
    app.post("/catalogs/roles")
        .acting_as(&admin)
        .json(body)
        .await
        .assert_ok();
    let id = app
        .scope(async || {
            let name = "{{ x }}";
            laravel::db::query!("SELECT id FROM roles WHERE name = {name}")
                .scalar::<u64>()
                .await
                .unwrap()
                .unwrap()
        })
        .await;

    let detail = app
        .get(format!("/catalogs/roles/{id}/detail"))
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(detail["role"]["name"], "{{ x }}");
    let page = app
        .get(format!("/catalogs/roles/{id}/edit"))
        .acting_as(&admin)
        .await
        .text();
    assert!(!page.contains("{{ x }}"));

    let save = json!({"name": detail["role"]["name"], "description": detail["role"]["description"], "permissions": enabled(&detail)});
    app.put(format!("/catalogs/roles/{id}"))
        .acting_as(&admin)
        .json(save)
        .await
        .assert_ok();
    let again = app
        .get(format!("/catalogs/roles/{id}/detail"))
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(again["role"], detail["role"]);

    Ok(())
}
