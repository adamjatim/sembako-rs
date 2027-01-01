use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions::orders;
use crate::models::{OrderPolicy, Return, User, UserRole};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreReturnInput {
    #[validate(required, min_value(1))]
    pub order_id: i64,
    #[validate(required, min_value(1))]
    pub product_id: i64,
    #[validate(required, min_value(1))]
    pub quantity: i64,
    #[validate(required, max_length(500))]
    pub reason: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    laravel::abort_unless(user.has_role(&[UserRole::Admin, UserRole::Kasir]), 403)?;

    let returns = Return::query()
        .with((Return::order, Return::product, Return::user))
        .order_by(Return::id.desc())
        .paginate(25)
        .await?;

    Ok(view(
        "returns.index",
        data! {
            title => "Catatan Retur Barang",
            returns,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreReturnInput>,
) -> laravel::Result<Redirect> {
    let order = crate::models::Order::find_or_fail(input.order_id).await?;
    user.authorize(OrderPolicy::record_return, &order).await?;

    orders::record_return(
        &user,
        input.order_id,
        input.product_id,
        input.quantity,
        &input.reason,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        "Penerimaan barang retur berhasil dicatat ke stok gudang.",
    ))
}
