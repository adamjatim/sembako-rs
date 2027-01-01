use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions::orders::{CartItem, build_cart_rows, checkout_pos};
use crate::http::handlers::pos_receipts;
use crate::models::{Product, User};

#[laravel::query]
#[derive(Serialize)]
pub struct PosFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

pub fn read_cart(session: &Session) -> Vec<CartItem> {
    session.get("pos_cart").unwrap_or_default()
}

pub fn write_cart(session: &Session, cart: Vec<CartItem>) {
    session.put("pos_cart", cart);
}

pub async fn index(session: Session, Query(filters): Query<PosFilters>) -> laravel::Result<View> {
    let mut query = Product::query()
        .filter(Product::published_at.is_not_null())
        .order_by(Product::name.asc())
        .order_by(Product::id.asc());

    if let Some(search) = filters.search.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Product::name.contains(search) | Product::sku.contains(search));
    }

    let products = query.get().await?;
    let cart = read_cart(&session);
    let (rows, total) = build_cart_rows(&cart, false).await?;

    Ok(view(
        "kasir.index",
        data! {
            title => "Kasir POS",
            products,
            rows,
            total,
            filters,
        },
    ))
}

pub async fn create(session: Session) -> laravel::Result<View> {
    let cart = read_cart(&session);
    let (rows, total) = build_cart_rows(&cart, false).await?;

    Ok(view(
        "kasir.checkout",
        data! {
            title => "Konfirmasi Penjualan POS",
            rows,
            total,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
) -> laravel::Result<Redirect> {
    let cart = read_cart(&session);
    if cart.is_empty() {
        return Ok(redirect!(index).with("error", "Keranjang kasir masih kosong."));
    }

    let order = checkout_pos(&user, &cart).await?;

    write_cart(&session, Vec::new());

    Ok(redirect!(pos_receipts::show, &order).with("status", "Transaksi POS berhasil dicatat."))
}
