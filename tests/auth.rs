use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_login_and_registration_pages(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");
}

#[laravel::test]
async fn people_can_register(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "name": "Ada Lovelace", "email": "ada@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_email_and_matching_passwords(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Someone"),
            ("email", existing.email.as_str()),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "something-else-entirely"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_guest();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "secret-password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "not-the-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_guest()
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_sent_to_the_dashboard_from_guest_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.get("/").acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}
