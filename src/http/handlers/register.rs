use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::dashboard;
use crate::models::{User, UserRole};

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,

    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,

    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn create() -> View {
    view(
        "auth.register",
        data! {
            title => "Daftar Akun",
        },
    )
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        role: UserRole::Member,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(dashboard::show).with("status", "Akun member berhasil dibuat."))
}
