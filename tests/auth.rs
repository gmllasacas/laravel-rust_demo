use app::models::User;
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
