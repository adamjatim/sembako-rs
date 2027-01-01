use app::models::{
    MovementType, Order, OrderItem, OrderStatus, OrderType, Product, Return, StockMovement, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn member_can_cancel_pending_order_once_and_restore_etalase_stock(
    app: Application,
) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let other_member = User::factory().member().create().await?;
    let product = Product::factory().with_etalase(5).with_gudang(10).create().await?;

    let order = create!(Order::factory().online() {
        user: &member,
        total: 50_000,
    })
    .await?;

    create!(OrderItem::factory() {
        order: &order,
        product: &product,
        product_name: &product.name,
        price: 25_000,
        quantity: 2,
        subtotal: 50_000,
    })
    .await?;

    app.post(format!("/pesanan/{}/cancel", order.id))
        .acting_as(&other_member)
        .form([("reason", "Coba batalkan pesanan orang lain")])
        .await
        .assert_forbidden();

    app.post(format!("/pesanan/{}/cancel", order.id))
        .acting_as(&member)
        .from(format!("/pesanan/{}", order.id))
        .form([("reason", "Salah alamat")])
        .await
        .assert_redirect_back();

    let cancelled = Order::find_or_fail(order.id).await?;
    assert_eq!(cancelled.status, OrderStatus::Cancelled);
    assert!(cancelled.cancelled_at.is_some());
    assert_eq!(Product::find_or_fail(product.id).await?.stock_etalase, 7);

    // Pembatalan kedua ditolak dan tidak menggandakan stok
    app.post(format!("/pesanan/{}/cancel", order.id))
        .acting_as(&member)
        .from(format!("/pesanan/{}", order.id))
        .form([("reason", "Ulangi")])
        .await
        .assert_redirect_back_with_errors(&["reason"]);

    assert_eq!(Product::find_or_fail(product.id).await?.stock_etalase, 7);
    assert_eq!(
        StockMovement::query()
            .filter(StockMovement::product_id.eq(product.id))
            .filter(StockMovement::r#type.eq(MovementType::Cancel))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn kasir_can_record_return_to_gudang_without_exceeding_purchased_quantity(
    app: Application,
) -> laravel::Result<()> {
    let kasir = User::factory().kasir().create().await?;
    let member = User::factory().member().create().await?;
    let product = Product::factory().with_gudang(10).with_etalase(5).create().await?;

    let order = create!(Order::factory() {
        user: &kasir,
        total: 75_000,
    })
    .await?;

    create!(OrderItem::factory() {
        order: &order,
        product: &product,
        product_name: &product.name,
        price: 25_000,
        quantity: 3,
        subtotal: 75_000,
    })
    .await?;

    app.post("/admin/returns")
        .acting_as(&member)
        .form([
            ("order_id", order.id.to_string().as_str()),
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "1"),
            ("reason", "Rusak"),
        ])
        .await
        .assert_forbidden();

    app.post("/admin/returns")
        .acting_as(&kasir)
        .from(format!("/pesanan/{}", order.id))
        .form([
            ("order_id", order.id.to_string().as_str()),
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "2"),
            ("reason", "Kemasan bocor"),
        ])
        .await
        .assert_redirect_back();

    let after_first = Product::find_or_fail(product.id).await?;
    assert_eq!(after_first.stock_gudang, 12);
    assert_eq!(after_first.stock_etalase, 5);

    // Total pembelian 3, sudah diretur 2 -> retur 2 lagi harus ditolak
    app.post("/admin/returns")
        .acting_as(&kasir)
        .from(format!("/pesanan/{}", order.id))
        .form([
            ("order_id", order.id.to_string().as_str()),
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "2"),
            ("reason", "Melebihi sisa"),
        ])
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    assert_eq!(Return::query().filter(Return::order_id.eq(order.id)).count().await?, 1);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_gudang, 12);

    Ok(())
}


#[laravel::test]
async fn returns_require_a_valid_order_type_and_settled_status(
    app: Application,
) -> laravel::Result<()> {
    let kasir = User::factory().kasir().create().await?;
    let member = User::factory().member().create().await?;
    let courier = User::factory().kurir().create().await?;
    let product = Product::factory().with_gudang(0).with_etalase(10).create().await?;

    let pos_delivered = create!(Order::factory() {
        user: &kasir,
        order_type: OrderType::Pos,
        status: OrderStatus::Delivered,
    })
    .await?;
    create!(OrderItem::factory() {
        order: &pos_delivered,
        product: &product,
        product_name: &product.name,
        quantity: 2,
        price: 25_000,
        subtotal: 50_000,
    })
    .await?;

    let online_completed = create!(Order::factory() {
        user: &member,
        order_type: OrderType::Online,
        status: OrderStatus::Completed,
    })
    .await?;
    create!(OrderItem::factory() {
        order: &online_completed,
        product: &product,
        product_name: &product.name,
        quantity: 2,
        price: 25_000,
        subtotal: 50_000,
    })
    .await?;

    let online_delivered = create!(Order::factory().delivered(&courier) {
        user: &member,
    })
    .await?;
    create!(OrderItem::factory() {
        order: &online_delivered,
        product: &product,
        product_name: &product.name,
        quantity: 2,
        price: 25_000,
        subtotal: 50_000,
    })
    .await?;

    for order in [&pos_delivered, &online_completed] {
        app.post("/admin/returns")
            .acting_as(&kasir)
            .from(format!("/pesanan/{}", order.id))
            .form([
                ("order_id", order.id.to_string().as_str()),
                ("product_id", product.id.to_string().as_str()),
                ("quantity", "1"),
                ("reason", "Barang dikembalikan"),
            ])
            .await
            .assert_redirect_back_with_errors(&["quantity"]);
    }

    app.post("/admin/returns")
        .acting_as(&kasir)
        .from(format!("/pesanan/{}", online_delivered.id))
        .form([
            ("order_id", online_delivered.id.to_string().as_str()),
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "1"),
            ("reason", "Barang dikembalikan"),
        ])
        .await
        .assert_redirect_back();

    assert_eq!(Return::query().count().await?, 1);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_gudang, 1);

    Ok(())
}

#[laravel::test]
async fn returns_reject_zero_and_negative_quantities(
    app: Application,
) -> laravel::Result<()> {
    let kasir = User::factory().kasir().create().await?;
    let product = Product::factory().with_gudang(0).create().await?;
    let order = create!(Order::factory() { user: &kasir }).await?;
    create!(OrderItem::factory() {
        order: &order,
        product: &product,
        product_name: &product.name,
        quantity: 3,
        price: 25_000,
        subtotal: 75_000,
    })
    .await?;

    for quantity in ["0", "-1"] {
        app.post("/admin/returns")
            .acting_as(&kasir)
            .from(format!("/pesanan/{}", order.id))
            .form([
                ("order_id", order.id.to_string().as_str()),
                ("product_id", product.id.to_string().as_str()),
                ("quantity", quantity),
                ("reason", "Barang rusak"),
            ])
            .await
            .assert_redirect_back_with_errors(&["quantity"]);
    }

    assert_eq!(Return::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_gudang, 0);

    Ok(())
}
