use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{MovementType, ProductPolicy, StockMovement, User};

#[laravel::query]
#[derive(Serialize)]
pub struct StockHistoryFilters {
    pub r#type: Option<MovementType>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StockHistoryFilters>,
) -> laravel::Result<View> {
    user.authorize(ProductPolicy::view_stock_history, ()).await?;

    let mut query = StockMovement::query()
        .with((StockMovement::product, StockMovement::user))
        .order_by(StockMovement::id.desc());

    if let Some(movement_type) = filters.r#type {
        query = query.filter(StockMovement::r#type.eq(movement_type));
    }

    let movements = query.paginate(25).await?.appends(&filters);

    Ok(view(
        "stock_history.index",
        data! {
            title => "Riwayat Pergerakan Stok",
            movements,
            filters,
        },
    ))
}
