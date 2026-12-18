use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn register_page_renders_for_guests(app: Application) {
    app.get("/register").await.assert_ok();
}

#[laravel::test]
async fn visitors_can_register_and_are_logged_in(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Alice Example"),
            ("email", "Alice@Example.com"),
            ("password", "secret-pass-123"),
            ("password_confirmation", "secret-pass-123"),
        ])
        .await;

    response
        .assert_redirect_to("/tasks")
        .assert_authenticated();

    let user = User::query()
        .filter(User::email.eq("alice@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.name, "Alice Example");

    Ok(())
}

#[laravel::test]
async fn registration_rejects_duplicate_email(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("taken@example.com"))
        .create()
        .await?;

    let response = app
        .post("/register")
        .form([
            ("name", "Bob"),
            ("email", "taken@example.com"),
            ("password", "secret-pass-123"),
            ("password_confirmation", "secret-pass-123"),
        ])
        .await;

    response
        .assert_invalid(&["email"])
        .assert_guest();

    assert_eq!(
        User::query().filter(User::email.eq("taken@example.com")).count().await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn registration_requires_matching_password_confirmation(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Bob"),
            ("email", "bob@example.com"),
            ("password", "secret-pass-123"),
            ("password_confirmation", "different-pass"),
        ])
        .await;

    response
        .assert_invalid(&["password"])
        .assert_guest();

    assert_eq!(
        User::query().filter(User::email.eq("bob@example.com")).count().await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn login_page_renders_for_guests(app: Application) {
    app.get("/login").await.assert_ok();
}

#[laravel::test]
async fn users_can_log_in_with_valid_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-pass-123" }).await?;

    let response = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "secret-pass-123"),
        ])
        .await;

    response
        .assert_redirect_to("/tasks")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn login_fails_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-pass-123" }).await?;

    let response = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "wrong-password"),
        ])
        .await;

    response
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_fails_with_unknown_email(app: Application) {
    let response = app
        .post("/login")
        .form([
            ("email", "nobody@example.com"),
            ("password", "secret-pass-123"),
        ])
        .await;

    response
        .assert_invalid(&["email"])
        .assert_guest();
}

#[laravel::test]
async fn authenticated_users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/logout").acting_as(&user).await;

    response
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_post_logout(app: Application) {
    app.post("/logout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn guests_are_redirected_to_login_from_tasks(app: Application) {
    app.get("/tasks").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_tasks_and_root_redirects_to_tasks(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/tasks").acting_as(&user).await.assert_ok();
    app.get("/").acting_as(&user).await.assert_redirect_to("/tasks");

    Ok(())
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_guest_auth_pages(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/tasks");

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/tasks");

    Ok(())
}

#[laravel::test]
async fn logging_out_blocks_subsequent_requests_to_tasks(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-pass-123" }).await?;

    let login_response = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "secret-pass-123"),
        ])
        .await;

    login_response.assert_redirect_to("/tasks");

    let logout_response = app
        .post("/logout")
        .with_cookies_from(&login_response)
        .await;

    logout_response
        .assert_redirect_to("/login")
        .assert_guest();

    app.get("/tasks")
        .with_cookies_from(&logout_response)
        .await
        .assert_redirect_to("/login");

    Ok(())
}
