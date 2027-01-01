use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::inventory;
use crate::models::{ProductPolicy, User};

#[laravel::input]
#[validate(authorize(ProductPolicy::adjust_etalase))]
pub struct AdjustStockInput {
    #[validate(required, min_value(1))]
    pub product_id: i64,
    #[validate(required, min_value(1))]
    pub quantity: i64,
    #[validate(max_length(500))]
    pub note: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AdjustStockInput>,
) -> laravel::Result<Redirect> {
    let product = inventory::adjust_etalase(&user, input.product_id, input.quantity, input.note).await?;

    Ok(Redirect::back().with(
        "status",
        format!(
            "Penyesuaian pengurangan {} unit {} di etalase dicatat.",
            input.quantity, product.name
        ),
    ))
}
