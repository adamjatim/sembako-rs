use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::orders;
use crate::models::{Order, OrderPolicy, User};

#[laravel::input]
#[validate(authorize(OrderPolicy::cancel, route))]
pub struct CancelOrderInput {
    #[validate(required, max_length(500))]
    pub reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<CancelOrderInput>,
) -> laravel::Result<Redirect> {
    orders::cancel_order(&user, order.id, &input.reason).await?;

    Ok(Redirect::back().with("status", "Pesanan dibatalkan dan stok etalase telah dikembalikan."))
}
