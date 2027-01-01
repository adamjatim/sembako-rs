use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::inventory;
use crate::models::{ProductPolicy, User};

#[laravel::input]
#[validate(authorize(ProductPolicy::receive_stock))]
pub struct ReceiveStockInput {
    #[validate(required, min_value(1))]
    pub product_id: i64,
    #[validate(required, min_value(1))]
    pub quantity: i64,
    #[validate(max_length(500))]
    pub note: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ReceiveStockInput>,
) -> laravel::Result<Redirect> {
    let product = inventory::receive_to_gudang(&user, input.product_id, input.quantity, input.note).await?;

    Ok(Redirect::back().with(
        "status",
        format!(
            "Penerimaan {} unit {} ke gudang dicatat.",
            input.quantity, product.name
        ),
    ))
}
