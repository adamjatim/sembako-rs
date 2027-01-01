use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Product, ProductPolicy, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut product: Product,
) -> laravel::Result<Redirect> {
    user.authorize(ProductPolicy::publish, &product).await?;

    update!(product {
        published_at: Some(laravel::now()),
    })
    .await?;

    Ok(Redirect::back().with("status", "Produk dipublikasikan ke katalog."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut product: Product,
) -> laravel::Result<Redirect> {
    user.authorize(ProductPolicy::publish, &product).await?;

    update!(product { published_at: None }).await?;

    Ok(Redirect::back().with("status", "Produk dikembalikan ke draft."))
}
