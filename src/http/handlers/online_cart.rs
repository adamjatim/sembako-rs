use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::actions::orders::{CartItem, build_cart_rows};
use crate::models::Product;

pub fn read_cart(session: &Session) -> Vec<CartItem> {
    session.get("online_cart").unwrap_or_default()
}

pub fn write_cart(session: &Session, cart: Vec<CartItem>) {
    session.put("online_cart", cart);
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddOnlineCartItem {
    #[validate(required, min_value(1))]
    pub product_id: i64,
    #[serde(default = "default_quantity")]
    #[validate(min_value(1), max_value(999))]
    pub quantity: i64,
}

fn default_quantity() -> i64 {
    1
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOnlineCartItem {
    #[validate(required, min_value(1))]
    pub product_id: i64,
    #[validate(required, min_value(0), max_value(999))]
    pub quantity: i64,
}

pub async fn show(session: Session) -> laravel::Result<View> {
    let cart = read_cart(&session);
    let (rows, total) = build_cart_rows(&cart, true).await?;

    Ok(view(
        "online_cart.index",
        data! {
            title => "Keranjang Belanja",
            rows,
            total,
        },
    ))
}

pub async fn store(session: Session, Valid(input): Valid<AddOnlineCartItem>) -> laravel::Result<Redirect> {
    let Some(product) = Product::find(input.product_id).await? else {
        laravel::abort!(404, "Produk tidak ditemukan.");
    };

    if !product.is_published() {
        laravel::abort!(404, "Produk tidak ditemukan.");
    }

    let mut cart = read_cart(&session);
    let existing_qty = cart
        .iter()
        .find(|item| item.product_id == product.id)
        .map_or(0, |item| item.quantity);
    let next_qty = existing_qty + input.quantity;

    if next_qty > 999 {
        return Ok(redirect!(show).with("error", "Jumlah maksimum per produk adalah 999 unit."));
    }

    if product.stock_etalase < next_qty {
        return Ok(redirect!(show).with(
            "error",
            format!(
                "Stok etalase {} hanya tersedia {} unit.",
                product.name, product.stock_etalase
            ),
        ));
    }

    if let Some(item) = cart.iter_mut().find(|item| item.product_id == product.id) {
        item.quantity = next_qty;
    } else {
        cart.push(CartItem {
            product_id: product.id,
            quantity: next_qty,
        });
    }

    write_cart(&session, cart);

    Ok(redirect!(show).with("status", format!("{} ditambahkan ke keranjang.", product.name)))
}

pub async fn update(session: Session, Valid(input): Valid<UpdateOnlineCartItem>) -> laravel::Result<Redirect> {
    let mut cart = read_cart(&session);

    if input.quantity == 0 {
        cart.retain(|item| item.product_id != input.product_id);
        write_cart(&session, cart);
        return Ok(redirect!(show));
    }

    let Some(product) = Product::find(input.product_id).await? else {
        laravel::abort!(404, "Produk tidak ditemukan.");
    };

    if input.quantity > product.stock_etalase {
        invalid!(
            quantity => format!(
                "Stok etalase {} hanya tersisa {} unit.",
                product.name, product.stock_etalase
            )
        );
    }

    if let Some(item) = cart.iter_mut().find(|item| item.product_id == input.product_id) {
        item.quantity = input.quantity;
    }

    write_cart(&session, cart);

    Ok(redirect!(show))
}

pub async fn destroy(session: Session, Params(product_id): Params<i64>) -> Redirect {
    let mut cart = read_cart(&session);
    cart.retain(|item| item.product_id != product_id);
    write_cart(&session, cart);

    redirect!(show)
}
