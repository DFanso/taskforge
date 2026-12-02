use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_welcome_page(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Welcome");
}

#[laravel::test]
async fn guests_are_sent_to_log_in_before_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/projects").await.assert_redirect_to("/login");
}
