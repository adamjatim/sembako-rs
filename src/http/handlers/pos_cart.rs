use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::orders::CartItem;
use crate::http::handlers::pos_orders::{self, read_cart, write_cart};
use crate::models::Product;

#[laravel::input]
#[validate(authenticated)]
pub struct AddPosCartItem {
    #[validate(required, min_value(1))]
    pub product_id: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePosCartItem {
    #[validate(required, min_value(1))]
    pub product_id: i64,
    #[validate(required, min_value(0), max_value(999))]
    pub quantity: i64,
}

pub async fn store(session: Session, Valid(input): Valid<AddPosCartItem>) -> laravel::Result<Redirect> {
    let Some(product) = Product::find(input.product_id).await? else {
        laravel::abort!(404, "Produk tidak ditemukan.");
    };

    if !product.is_published() {
        laravel::abort!(404, "Produk tidak ditemukan.");
    }

    let mut cart = read_cart(&session);
    let current_qty = cart
        .iter()
        .find(|item| item.product_id == product.id)
        .map_or(0, |item| item.quantity);

    if product.stock_etalase <= current_qty {
        return Ok(redirect!(pos_orders::index).with(
            "error",
            format!(
                "Stok etalase {} hanya tersedia {} unit.",
                product.name, product.stock_etalase
            ),
        ));
    }

    if let Some(item) = cart.iter_mut().find(|item| item.product_id == product.id) {
        item.quantity += 1;
    } else {
        cart.push(CartItem {
            product_id: product.id,
            quantity: 1,
        });
    }

    write_cart(&session, cart);

    Ok(redirect!(pos_orders::index))
}

pub async fn update(session: Session, Valid(input): Valid<UpdatePosCartItem>) -> laravel::Result<Redirect> {
    let mut cart = read_cart(&session);

    if input.quantity == 0 {
        cart.retain(|item| item.product_id != input.product_id);
        write_cart(&session, cart);
        return Ok(redirect!(pos_orders::index));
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

    Ok(redirect!(pos_orders::index))
}

pub async fn destroy(session: Session, Params(product_id): Params<i64>) -> Redirect {
    let mut cart = read_cart(&session);
    cart.retain(|item| item.product_id != product_id);
    write_cart(&session, cart);

    redirect!(pos_orders::index)
}
