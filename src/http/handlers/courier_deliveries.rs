use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::orders;
use crate::models::{Order, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
) -> laravel::Result<Redirect> {
    orders::mark_delivered(&user, order.id).await?;

    Ok(Redirect::back().with("status", "Pesanan ditandai telah diterima pelanggan."))
}
