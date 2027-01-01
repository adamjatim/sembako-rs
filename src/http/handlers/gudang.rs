use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Product, ProductPolicy, User};

#[laravel::query]
#[derive(Serialize)]
pub struct InventoryFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<InventoryFilters>,
) -> laravel::Result<View> {
    user.authorize(ProductPolicy::receive_stock, ()).await?;

    let mut query = Product::query()
        .order_by(Product::name.asc())
        .order_by(Product::id.asc());

    if let Some(search) = filters.search.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Product::name.contains(search) | Product::sku.contains(search));
    }

    let products = query.paginate(20).await?.appends(&filters);

    Ok(view(
        "gudang.index",
        data! {
            title => "Stok Gudang",
            products,
            filters,
        },
    ))
}
