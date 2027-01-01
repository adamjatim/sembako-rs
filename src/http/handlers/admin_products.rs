use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::models::{OrderItem, Product, ProductPolicy, Return, StockMovement, User};

#[laravel::query]
#[derive(Serialize)]
pub struct AdminProductFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[laravel::input(fills = Product)]
#[validate(authorize(ProductPolicy::create))]
pub struct StoreProduct {
    #[validate(required, max_length(50), unique(Product::sku))]
    pub sku: String,
    #[validate(required, max_length(200))]
    pub name: String,
    #[validate(max_length(100))]
    pub category: Option<String>,
    #[validate(required, min_value(100))]
    pub price: i64,
    #[validate(min_value(0))]
    pub member_discount: i64,
}

#[laravel::input(fills = Product)]
#[validate(authorize(ProductPolicy::update, route))]
pub struct UpdateProduct {
    #[validate(required, max_length(50))]
    pub sku: String,
    #[validate(required, max_length(200))]
    pub name: String,
    #[validate(max_length(100))]
    pub category: Option<String>,
    #[validate(required, min_value(100))]
    pub price: i64,
    #[validate(min_value(0))]
    pub member_discount: i64,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AdminProductFilters>,
) -> laravel::Result<View> {
    user.authorize(ProductPolicy::view_any, ()).await?;

    let mut query = Product::query().order_by(Product::id.desc());
    if let Some(search) = filters.search.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(Product::name.contains(search) | Product::sku.contains(search));
    }

    let products = query.paginate(20).await?.appends(&filters);

    Ok(view(
        "admin.products.index",
        data! {
            title => "Kelola Produk",
            products,
            filters,
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(ProductPolicy::create, ()).await?;

    Ok(view(
        "admin.products.create",
        data! {
            title => "Tambah Produk",
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreProduct>) -> laravel::Result<Redirect> {
    if input.member_discount >= input.price {
        invalid!(member_discount => "Potongan member harus lebih kecil dari harga normal.");
    }

    create!(Product {
        stock_gudang: 0,
        stock_etalase: 0,
        published_at: None,
        ..input
    })
    .await?;

    Ok(redirect!(index).with("status", "Produk baru berhasil disimpan sebagai draft."))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    product: Product,
) -> laravel::Result<View> {
    user.authorize(ProductPolicy::update, &product).await?;

    Ok(view(
        "admin.products.edit",
        data! {
            title => "Edit Produk",
            product,
        },
    ))
}

pub async fn update(
    mut product: Product,
    Valid(input): Valid<UpdateProduct>,
) -> laravel::Result<Redirect> {
    if input.member_discount >= input.price {
        invalid!(member_discount => "Potongan member harus lebih kecil dari harga normal.");
    }

    let duplicate = Product::query()
        .filter(Product::sku.eq(&input.sku))
        .filter(Product::id.ne(product.id))
        .exists()
        .await?;

    if duplicate {
        invalid!(sku => "SKU sudah digunakan produk lain.");
    }

    update!(product { ..input }).await?;

    Ok(redirect!(index).with("status", "Perubahan produk berhasil disimpan."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    product: Product,
) -> laravel::Result<Redirect> {
    user.authorize(ProductPolicy::delete, &product).await?;

    let has_history = OrderItem::query()
        .filter(OrderItem::product_id.eq(product.id))
        .exists()
        .await?
        || StockMovement::query()
            .filter(StockMovement::product_id.eq(product.id))
            .exists()
            .await?
        || Return::query()
            .filter(Return::product_id.eq(product.id))
            .exists()
            .await?;

    if has_history {
        return Ok(redirect!(index).with(
            "error",
            "Produk yang memiliki riwayat transaksi atau stok tidak dapat dihapus. Gunakan Unpublish untuk menyembunyikannya dari katalog.",
        ));
    }

    product.delete().await?;

    Ok(redirect!(index).with("status", "Produk berhasil dihapus."))
}
