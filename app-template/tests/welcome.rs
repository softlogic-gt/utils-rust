use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_mounts_the_csgt_layout(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html("<csgt-layout")
        .assert_see_html(r#"id="app""#);
}

#[laravel::test]
async fn the_welcome_page_is_a_guest_page_with_an_empty_menu(app: Application) {
    app.get("/")
        .await
        .assert_view_is("welcome")
        .assert_see_html("guest")
        .assert_see_html("menu='[]'");
}
