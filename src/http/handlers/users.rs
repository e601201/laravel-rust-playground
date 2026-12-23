use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct EditUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255), unique(User::email, ignore = route("user")))]
    pub email: String,
    #[fill(skip)]
    #[validate(password, confirmed)]
    pub password: Option<Password>,
}

#[laravel::auth::page(home)]
pub async fn index() -> laravel::Result<Page> {
    let users = User::query().order_by(User::id.desc()).paginate(15).await?;

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn create() -> Page {
    inertia::render("Users/Create", props! {})
}

pub async fn store(Valid(input): Valid<NewUser>) -> laravel::Result<Redirect> {
    let user = create!(User { ..input }).await?;

    inertia::flash("toast", "User created.")?;

    Ok(redirect!(show, &user))
}

pub async fn show(user: User) -> Page {
    inertia::render("Users/Show", props! { user })
}

pub async fn edit(user: User) -> Page {
    inertia::render("Users/Edit", props! { user })
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(current): Authenticated<User>,
    mut user: User,
    Valid(input): Valid<EditUser>,
) -> laravel::Result<Redirect> {
    update!(user { ..&input }).await?;

    if let Some(password) = &input.password {
        if user.id == current.id {
            auth.update_password(password).await?;
        } else {
            update!(user { password: password }).await?;
        }
    }

    inertia::flash("toast", "User updated.")?;

    Ok(redirect!(show, &user))
}

pub async fn destroy(user: User) -> laravel::Result<Redirect> {
    user.delete().await?;

    inertia::flash("toast", "User deleted.")?;

    Ok(redirect!(index))
}
