use app::http::handlers::users;
use app::models::User;
use laravel::hash;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_index_lists_users(app: Application) -> laravel::Result<()> {
    User::factory().count(2).create().await?;

    app.get("/users")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Index")
        .has_count("users.data", 2)
        .missing("users.data.0.password");

    Ok(())
}

#[laravel::test]
async fn the_create_page_renders(app: Application) {
    app.get("/users/create")
        .await
        .assert_inertia()
        .component("Users/Create");
}

#[laravel::test]
async fn the_show_page_displays_the_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(users::show, &user)?)
        .await
        .assert_inertia()
        .component("Users/Show")
        .equals("user.email", &user.email)
        .missing("user.password");

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/users")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect();

    let user = User::query()
        .filter(User::email.eq("taylor@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.name, "Taylor");
    assert!(hash::check("secret-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn creating_a_user_rejects_invalid_input(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;

    app.post("/users")
        .from("/users/create")
        .form([
            ("name", ""),
            ("email", existing.email.as_str()),
            ("password", "secret-password"),
            ("password_confirmation", "different-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    app.assert_database_count("users", 1).await;

    Ok(())
}
