use app::http::handlers::users;
use app::models::User;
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
