use std::collections::BTreeSet;

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Product, User};

#[laravel::query]
#[derive(Serialize)]
pub struct ProductFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,

    #[validate(max_length(50))]
    pub category: Option<String>,

    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
pub struct CatalogItem {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category: Option<String>,
    pub price: i64,
    pub member_discount: i64,
    pub member_price: i64,
    pub stock_etalase: i64,
}

impl From<Product> for CatalogItem {
    fn from(product: Product) -> Self {
        let member_price = product.member_price();

        Self {
            id: product.id,
            sku: product.sku,
            name: product.name,
            category: product.category,
            price: product.price,
            member_discount: product.member_discount,
            member_price,
            stock_etalase: product.stock_etalase,
        }
    }
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<View> {
    let mut query = Product::query()
        .filter(Product::published_at.is_not_null())
        .order_by(Product::name.asc())
        .order_by(Product::id.asc());

    if let Some(search) = filters.search.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Product::name.contains(search) | Product::sku.contains(search));
    }

    if let Some(category) = filters.category.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Product::category.eq(category));
    }

    let products = query
        .paginate(12)
        .await?
        .appends(&filters)
        .map(CatalogItem::from);

    let categories: Vec<String> = Product::query()
        .filter(Product::published_at.is_not_null())
        .filter(Product::category.is_not_null())
        .order_by(Product::category.asc())
        .pluck(Product::category)
        .await?
        .into_iter()
        .flatten()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    Ok(view(
        "products.index",
        data! {
            title => "Katalog Produk",
            products,
            categories,
            filters,
        },
    ))
}

pub async fn show(auth: Auth<User>, product: Product) -> laravel::Result<View> {
    if !product.is_published() {
        laravel::abort!(404, "Produk tidak ditemukan.");
    }

    let user = auth.user().await?;
    let effective_price = product.price_for(user.as_ref());
    let member_price = product.member_price();
    let title = product.name.clone();

    Ok(view(
        "products.show",
        data! {
            title,
            product,
            effective_price,
            member_price,
        },
    ))
}
