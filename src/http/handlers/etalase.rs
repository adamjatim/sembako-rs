use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::gudang::InventoryFilters;
use crate::models::{Product, ProductPolicy, User};

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<InventoryFilters>,
) -> laravel::Result<View> {
    user.authorize(ProductPolicy::adjust_etalase, ()).await?;

    let mut query = Product::query()
        .order_by(Product::name.asc())
        .order_by(Product::id.asc());

    if let Some(search) = filters.search.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Product::name.contains(search) | Product::sku.contains(search));
    }

    let products = query.paginate(20).await?.appends(&filters);

    Ok(view(
        "etalase.index",
        data! {
            title => "Stok Etalase",
            products,
            filters,
        },
    ))
}
