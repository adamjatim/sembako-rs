use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions::orders::{CartItem, checkout_online};
use crate::http::handlers::online_cart::{read_cart, write_cart};
use crate::models::{
    Order, OrderItem, OrderPolicy, OrderStatus, OrderType, Return, User, UserRole,
};

#[laravel::query]
#[derive(Serialize)]
pub struct OrderFilters {
    pub status: Option<OrderStatus>,
    pub order_type: Option<OrderType>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OnlineCheckout {
    #[validate(required, max_length(500))]
    pub address: String,
    #[validate(required, max_length(30))]
    pub phone: String,
}

#[derive(Serialize)]
pub struct ReturnableItem {
    pub product_id: i64,
    pub product_name: String,
    pub purchased_quantity: i64,
    pub returned_quantity: i64,
    pub remaining_quantity: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<View> {
    let mut query = Order::query()
        .with((Order::user, Order::courier))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc());

    match user.role {
        UserRole::Member => {
            query = query.filter(Order::user_id.eq(user.id));
        }
        UserRole::Kurir => {
            query = query
                .filter(Order::order_type.eq(OrderType::Online))
                .filter(Order::courier_id.eq(Some(user.id)));
        }
        UserRole::Admin | UserRole::Kasir | UserRole::Manajer => {
            if let Some(order_type) = filters.order_type {
                query = query.filter(Order::order_type.eq(order_type));
            }
        }
        _ => laravel::abort!(403),
    }

    if let Some(status) = filters.status {
        query = query.filter(Order::status.eq(status));
    }

    let orders = query.paginate(20).await?.appends(&filters);
    let can_filter_type = user.has_role(&[UserRole::Admin, UserRole::Kasir, UserRole::Manajer]);

    let title = match user.role {
        UserRole::Member => "Pesanan Saya",
        UserRole::Kurir => "Daftar Pengiriman",
        _ => "Daftar Pesanan",
    };

    Ok(view(
        "orders.index",
        data! {
            title,
            orders,
            filters,
            can_filter_type,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<OnlineCheckout>,
) -> laravel::Result<Redirect> {
    let cart = read_cart(&session);
    if cart.is_empty() {
        return Ok(redirect!(crate::http::handlers::online_cart::show)
            .with("error", "Keranjang belanja masih kosong."));
    }

    let order = checkout_online(&user, &cart, &input.address, &input.phone).await?;

    write_cart(&session, Vec::<CartItem>::new());

    Ok(redirect!(show, &order).with("status", "Pesanan COD berhasil dibuat."))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
) -> laravel::Result<View> {
    user.authorize(OrderPolicy::view, &order).await?;

    order.load((Order::user, Order::courier)).await?;

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await?;

    let returns = Return::query()
        .with((Return::product, Return::user))
        .filter(Return::order_id.eq(order.id))
        .order_by(Return::id.desc())
        .get()
        .await?;

    let mut returned_by_product: HashMap<i64, i64> = HashMap::new();
    for entry in &returns {
        *returned_by_product.entry(entry.product_id).or_insert(0) += entry.quantity;
    }

    let returnable_items: Vec<ReturnableItem> = items
        .iter()
        .filter_map(|item| {
            let returned_quantity = *returned_by_product.get(&item.product_id).unwrap_or(&0);
            let remaining_quantity = (item.quantity - returned_quantity).max(0);
            (remaining_quantity > 0).then(|| ReturnableItem {
                product_id: item.product_id,
                product_name: item.product_name.clone(),
                purchased_quantity: item.quantity,
                returned_quantity,
                remaining_quantity,
            })
        })
        .collect();

    let can_assign_courier =
        user.can(OrderPolicy::assign_courier, &order).await?
            && order.is_online()
            && order.status == OrderStatus::Pending;

    let couriers = if can_assign_courier {
        User::query()
            .filter(User::role.eq(UserRole::Kurir))
            .order_by(User::name.asc())
            .get()
            .await?
    } else {
        Vec::new()
    };

    let can_manage_delivery = order.is_online()
        && ((order.status == OrderStatus::Pending
            && user.can(OrderPolicy::mark_shipping, &order).await?)
            || (order.status == OrderStatus::Shipping
                && user.can(OrderPolicy::mark_delivered, &order).await?));

    let can_cancel = order.is_online()
        && order.status == OrderStatus::Pending
        && user.can(OrderPolicy::cancel, &order).await?;

    let return_eligible = matches!(
        (order.order_type, order.status),
        (OrderType::Pos, OrderStatus::Completed)
            | (OrderType::Online, OrderStatus::Delivered)
    );
    let can_receive_return = return_eligible
        && !returnable_items.is_empty()
        && user.can(OrderPolicy::record_return, &order).await?;

    let title = format!("Pesanan {}", order.display_number());

    Ok(view(
        "orders.show",
        data! {
            title,
            order,
            items,
            returns,
            returnable_items,
            can_assign_courier,
            couriers,
            can_manage_delivery,
            can_cancel,
            can_receive_return,
        },
    ))
}
