use app::http::handlers::{sessions, users};
use app::models::User;
use laravel::hash;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_index_lists_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    User::factory().create().await?;

    app.get("/users")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Index")
        .has_count("users.data", 2)
        .missing("users.data.0.password");

    Ok(())
}

#[laravel::test]
async fn the_create_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/users/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Users/Create");

    Ok(())
}

#[laravel::test]
async fn the_show_page_displays_the_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(users::show, &user)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Users/Show")
        .equals("user.email", &user.email)
        .missing("user.password");

    Ok(())
}

#[laravel::test]
async fn the_edit_page_displays_the_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(users::edit, &user)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Users/Edit")
        .equals("user.email", &user.email)
        .missing("user.password");

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_created(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/users")
        .acting_as(&admin)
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
        .acting_as(&existing)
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

#[laravel::test]
async fn updating_with_a_blank_password_keeps_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(users::update, &user)?)
        .acting_as(&user)
        .form([
            ("name", "New Name"),
            ("email", user.email.as_str()),
            ("password", ""),
            ("password_confirmation", ""),
        ])
        .await
        .assert_redirect_to(route!(users::show, &user)?);

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "New Name");
    assert!(hash::check("password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn a_users_password_can_be_changed(app: Application) -> laravel::Result<()> {
    let other = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.put(route!(users::update, &user)?)
        .acting_as(&other)
        .form([
            ("name", user.name.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(route!(users::show, &user)?);

    let user = User::find_or_fail(user.id).await?;

    assert!(hash::check("new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn updating_rejects_another_users_email_and_an_unconfirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.put(route!(users::update, &user)?)
        .acting_as(&user)
        .from(&route!(users::edit, &user)?)
        .form([
            ("name", "New Name"),
            ("email", other.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", ""),
        ])
        .await
        .assert_redirect_back_with_errors(&["email", "password"]);

    assert_eq!(User::find_or_fail(user.id).await?.name, user.name);

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_deleted(app: Application) -> laravel::Result<()> {
    let other = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.delete(route!(users::destroy, &user)?)
        .acting_as(&other)
        .await
        .assert_redirect_to(route!(users::index)?);

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn changing_your_own_password_keeps_you_logged_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .put(route!(users::update, &user)?)
        .acting_as(&user)
        .form([
            ("name", "New Name"),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await;

    app.get("/users").with_cookies_from(&response).await.assert_ok();

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "New Name");
    assert!(hash::check("new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_manage_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for path in [
        route!(users::index)?,
        route!(users::create)?,
        route!(users::show, &user)?,
        route!(users::edit, &user)?,
    ] {
        app.get(path).await.assert_redirect_to(route!(sessions::create)?);
    }

    app.post("/users").await.assert_redirect_to(route!(sessions::create)?);
    app.put(route!(users::update, &user)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);
    app.delete(route!(users::destroy, &user)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.assert_model_exists(&user).await;

    Ok(())
}
