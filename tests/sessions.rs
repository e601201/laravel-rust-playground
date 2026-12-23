use app::http::handlers::{sessions, users};
use app::models::User;
use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders_for_guests_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").await.assert_inertia().component("Login");

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(users::index)?);

    Ok(())
}

#[laravel::test]
async fn users_return_to_the_page_they_wanted_after_logging_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wanted = route!(users::edit, &user)?;

    let guest = app.get(&wanted).await;
    guest.assert_redirect_to(route!(sessions::create)?);

    let response = app
        .post("/login")
        .with_cookies_from(&guest)
        .form([
            ("email", user.email.to_uppercase().as_str()),
            ("password", "password"),
            ("remember", "on"),
        ])
        .await;

    response.assert_redirect_to(&wanted).assert_authenticated_as(&user);

    app.get("/users")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("auth.user.name", &user.name)
        .missing("auth.user.email");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failures_are_throttled(app: Application) -> laravel::Result<()> {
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
        .assert_too_many_requests()
        .assert_error::<TooManyAttempts>();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    Ok(())
}
