use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Order, OrderItem, OrderPolicy, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
) -> laravel::Result<View> {
    user.authorize(OrderPolicy::view_receipt, &order).await?;

    order.load(Order::user).await?;

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await?;

    Ok(view(
        "kasir.receipt",
        data! {
            title => "Struk Penjualan",
            order,
            items,
        },
    ))
}
