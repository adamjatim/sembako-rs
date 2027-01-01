use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{MovementType, Product, StockMovement, User};

pub async fn receive_to_gudang(
    user: &User,
    product_id: i64,
    quantity: i64,
    note: Option<String>,
) -> laravel::Result<Product> {
    db::transaction_with_attempts(3, async |_tx| {
        let Some(mut product) = Product::query()
            .filter(Product::id.eq(product_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404, "Produk tidak ditemukan.");
        };

        update!(product {
            stock_gudang += quantity,
        })
        .await?;

        create!(StockMovement {
            product_id: product.id,
            r#type: MovementType::In,
            quantity,
            from_location: None::<String>,
            to_location: Some("gudang"),
            note: note.clone(),
            user_id: Some(user.id),
            created_at: laravel::now(),
        })
        .await?;

        Ok(product)
    })
    .await
}

pub async fn move_to_etalase(
    user: &User,
    product_id: i64,
    quantity: i64,
    note: Option<String>,
) -> laravel::Result<Product> {
    db::transaction_with_attempts(3, async |_tx| {
        let Some(mut product) = Product::query()
            .filter(Product::id.eq(product_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404, "Produk tidak ditemukan.");
        };

        if product.stock_gudang < quantity {
            invalid!(quantity => format!("Stok gudang hanya tersisa {} unit.", product.stock_gudang));
        }

        update!(product {
            stock_gudang -= quantity,
            stock_etalase += quantity,
        })
        .await?;

        create!(StockMovement {
            product_id: product.id,
            r#type: MovementType::Move,
            quantity,
            from_location: Some("gudang"),
            to_location: Some("etalase"),
            note: note.clone(),
            user_id: Some(user.id),
            created_at: laravel::now(),
        })
        .await?;

        Ok(product)
    })
    .await
}

pub async fn adjust_etalase(
    user: &User,
    product_id: i64,
    quantity: i64,
    note: Option<String>,
) -> laravel::Result<Product> {
    db::transaction_with_attempts(3, async |_tx| {
        let Some(mut product) = Product::query()
            .filter(Product::id.eq(product_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404, "Produk tidak ditemukan.");
        };

        if product.stock_etalase < quantity {
            invalid!(quantity => format!("Stok etalase hanya tersisa {} unit.", product.stock_etalase));
        }

        update!(product {
            stock_etalase -= quantity,
        })
        .await?;

        create!(StockMovement {
            product_id: product.id,
            r#type: MovementType::Adjustment,
            quantity,
            from_location: Some("etalase"),
            to_location: None::<String>,
            note: note.clone(),
            user_id: Some(user.id),
            created_at: laravel::now(),
        })
        .await?;

        Ok(product)
    })
    .await
}
