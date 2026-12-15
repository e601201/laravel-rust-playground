use laravel::inertia::{self, Page, props};

use crate::models::User;

pub async fn index() -> laravel::Result<Page> {
    let users = User::query().order_by(User::id.desc()).paginate(15).await?;

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn show(user: User) -> Page {
    inertia::render("Users/Show", props! { user })
}
