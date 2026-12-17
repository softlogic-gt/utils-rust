#![cfg(feature = "admin")]

mod admin;

use admin::{serve, user};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn any_logged_in_user_sees_their_own_profile() -> laravel::Result<()> {
    let app = serve().await;
    let me = app.scope(async || user("{{ me }}", "me@example.com", &[]).await).await;
    app.scope(async || user("Other", "other@example.com", &[]).await).await;

    let page = app.get("/profile").acting_as(&me).await.assert_ok().text();
    assert!(page.contains("admin-profile"));
    assert!(!page.contains("me@example.com"), "values load as JSON");

    let detail = app.get("/profile/detail").acting_as(&me).await.assert_ok().json();
    assert_eq!(detail, json!({"name": "{{ me }}", "email": "me@example.com"}));

    Ok(())
}

#[laravel::test]
async fn name_and_email_are_validated_and_saved() -> laravel::Result<()> {
    let app = serve().await;
    let me = app.scope(async || user("Me", "me@example.com", &[]).await).await;
    app.scope(async || user("Other", "other@example.com", &[]).await).await;

    let response = app
        .post("/profile")
        .acting_as(&me)
        .json(json!({"name": "", "email": "nope"}))
        .await;
    response.assert_status(422);
    let errors = &response.json()["errors"];
    assert!(errors["name"].is_array() && errors["email"].is_array());

    let response = app
        .post("/profile")
        .acting_as(&me)
        .json(json!({"name": "Me", "email": "other@example.com"}))
        .await;
    assert!(response.json()["errors"]["email"].is_array(), "the email is unique");

    app.post("/profile")
        .acting_as(&me)
        .json(json!({"name": "Me Too", "email": "me@example.com"}))
        .await
        .assert_ok();
    let saved = app.get("/profile/detail").acting_as(&me).await.json();
    assert_eq!(saved["name"], "Me Too");

    let long = "x".repeat(256);
    app.post("/profile")
        .acting_as(&me)
        .json(json!({"name": long, "email": "me@example.com"}))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn the_password_changes_only_with_the_current_one() -> laravel::Result<()> {
    let app = serve().await;
    let me = app.scope(async || user("Me", "me@example.com", &[]).await).await;
    let base = |extra: Value| {
        let mut body = json!({"name": "Me", "email": "me@example.com", "change_password": true, "current_password": "password", "password": "a-new-password-1", "password_confirmation": "a-new-password-1"});
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        body
    };

    let response = app
        .post("/profile")
        .acting_as(&me)
        .json(base(json!({"current_password": "wrong"})))
        .await;
    response.assert_status(422);
    assert!(response.json()["errors"]["current_password"].is_array());

    app.post("/profile")
        .acting_as(&me)
        .json(base(json!({"password_confirmation": "other"})))
        .await
        .assert_status(422);
    app.post("/profile")
        .acting_as(&me)
        .json(base(json!({"password": "short", "password_confirmation": "short"})))
        .await
        .assert_status(422);
    app.scope(async || {
        let saved = User::find(me.id).await.unwrap().unwrap();
        assert!(
            laravel::hash::check("password", &saved.password).await,
            "nothing changed"
        );
    })
    .await;

    app.post("/profile")
        .acting_as(&me)
        .json(base(json!({})))
        .await
        .assert_ok();
    app.scope(async || {
        let saved = User::find(me.id).await.unwrap().unwrap();
        assert!(laravel::hash::check("a-new-password-1", &saved.password).await);
    })
    .await;

    // Without change_password the password fields are ignored.
    let body = json!({"name": "Me", "email": "me@example.com", "change_password": false, "password": "ignored-pass-1", "password_confirmation": "ignored-pass-1"});
    app.post("/profile").acting_as(&me).json(body).await.assert_ok();
    app.scope(async || {
        let saved = User::find(me.id).await.unwrap().unwrap();
        assert!(laravel::hash::check("a-new-password-1", &saved.password).await);
    })
    .await;

    Ok(())
}

#[laravel::test]
async fn only_the_logged_in_user_can_be_saved() -> laravel::Result<()> {
    let app = serve().await;
    let me = app.scope(async || user("Me", "me@example.com", &[]).await).await;
    let other = app.scope(async || user("Other", "other@example.com", &[]).await).await;

    let body = json!({"id": other.id, "name": "Taken over", "email": "me@example.com", "change_password": false});
    app.post("/profile").acting_as(&me).json(body).await.assert_ok();
    app.scope(async || {
        assert_eq!(User::find(other.id).await.unwrap().unwrap().name, "Other");
        assert_eq!(User::find(me.id).await.unwrap().unwrap().name, "Taken over");
    })
    .await;

    app.post("/profile")
        .json(json!({"name": "x", "email": "x@example.com"}))
        .await
        .assert_status(401);

    Ok(())
}
use admin::User;
