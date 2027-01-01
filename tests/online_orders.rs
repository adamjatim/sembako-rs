use app::models::{Order, OrderStatus, OrderType, Product, StockMovement, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn member_checkout_uses_member_price_and_is_atomic(app: Application) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let available = create!(Product::factory() {
        price: 50_000,
        member_discount: 5_000,
        stock_etalase: 4,
        stock_gudang: 10,
    })
    .await?;
    let scarce = Product::factory().with_etalase(1).create().await?;

    app.post("/pesanan/checkout")
        .acting_as(&member)
        .from("/keranjang")
        .with_session(json!({
            "online_cart": [
                { "product_id": available.id, "quantity": 2 },
                { "product_id": scarce.id, "quantity": 3 }
            ]
        }))
        .form([
            ("address", "Jl. Sudirman No. 12"),
            ("phone", "08123456789"),
        ])
        .await
        .assert_redirect_back_with_errors(&["cart"]);

    assert_eq!(Order::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(available.id).await?.stock_etalase, 4);

    let add = app
        .post("/keranjang/items")
        .acting_as(&member)
        .form([("product_id", available.id.to_string().as_str()), ("quantity", "2")])
        .await;
    add.assert_redirect_to("/keranjang");

    let checkout = app
        .post("/pesanan/checkout")
        .acting_as(&member)
        .with_cookies_from(&add)
        .form([
            ("address", "Jl. Sudirman No. 12"),
            ("phone", "08123456789"),
        ])
        .await;

    let order = Order::first_where(Order::user_id.eq(member.id))
        .await?
        .expect("online order should be created");
    assert_eq!(order.order_type, OrderType::Online);
    assert_eq!(order.status, OrderStatus::Pending);
    assert_eq!(order.total, 90_000);
    checkout
        .assert_redirect_to(format!("/pesanan/{}", order.id))
        .assert_session_where("online_cart", |cart: Vec<serde_json::Value>| cart.is_empty());

    assert_eq!(Product::find_or_fail(available.id).await?.stock_etalase, 2);

    Ok(())
}

#[laravel::test]
async fn orders_enforce_ownership_and_courier_delivery_transitions(
    app: Application,
) -> laravel::Result<()> {
    let member_a = User::factory().member().create().await?;
    let member_b = User::factory().member().create().await?;
    let courier_a = User::factory().kurir().create().await?;
    let courier_b = User::factory().kurir().create().await?;
    let admin = User::factory().admin().create().await?;

    let order = create!(Order::factory().online() { user: &member_a }).await?;

    app.get(format!("/pesanan/{}", order.id))
        .acting_as(&member_b)
        .await
        .assert_forbidden();

    app.get(format!("/pesanan/{}", order.id))
        .acting_as(&courier_a)
        .await
        .assert_forbidden();

    app.get(format!("/pesanan/{}", order.id))
        .acting_as(&member_a)
        .await
        .assert_ok()
        .assert_view_is("orders.show");

    app.post(format!("/admin/pesanan/{}/kurir", order.id))
        .acting_as(&admin)
        .from(format!("/pesanan/{}", order.id))
        .form([("courier_id", courier_a.id.to_string().as_str())])
        .await
        .assert_redirect_back();

    app.post(format!("/kurir/pesanan/{}/shipping", order.id))
        .acting_as(&courier_b)
        .await
        .assert_forbidden();

    // Tidak bisa langsung delivered sebelum shipping
    app.post(format!("/kurir/pesanan/{}/delivered", order.id))
        .acting_as(&courier_a)
        .from(format!("/pesanan/{}", order.id))
        .await
        .assert_redirect_back_with_errors(&["status"]);

    app.post(format!("/kurir/pesanan/{}/shipping", order.id))
        .acting_as(&courier_a)
        .from(format!("/pesanan/{}", order.id))
        .await
        .assert_redirect_back();

    let shipping = Order::find_or_fail(order.id).await?;
    assert_eq!(shipping.status, OrderStatus::Shipping);
    assert!(shipping.shipping_at.is_some());

    app.post(format!("/kurir/pesanan/{}/delivered", order.id))
        .acting_as(&courier_a)
        .from(format!("/pesanan/{}", order.id))
        .await
        .assert_redirect_back();

    let delivered = Order::find_or_fail(order.id).await?;
    assert_eq!(delivered.status, OrderStatus::Delivered);
    assert!(delivered.delivered_at.is_some());

    Ok(())
}


#[laravel::test]
async fn duplicate_cart_lines_are_aggregated_before_stock_validation(
    app: Application,
) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let product = Product::factory().with_etalase(5).create().await?;

    app.post("/pesanan/checkout")
        .acting_as(&member)
        .from("/keranjang")
        .with_session(json!({
            "online_cart": [
                { "product_id": product.id, "quantity": 4 },
                { "product_id": product.id, "quantity": 4 }
            ]
        }))
        .form([
            ("address", "Jl. Sudirman No. 12"),
            ("phone", "08123456789"),
        ])
        .await
        .assert_redirect_back_with_errors(&["cart"]);

    assert_eq!(Order::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_etalase, 5);
    assert_eq!(StockMovement::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn checkout_rejects_subtotal_overflow_without_writing_order(
    app: Application,
) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let product = create!(Product::factory() {
        price: i64::MAX,
        member_discount: 0,
        stock_etalase: 2,
    })
    .await?;

    app.post("/pesanan/checkout")
        .acting_as(&member)
        .from("/keranjang")
        .with_session(json!({
            "online_cart": [{ "product_id": product.id, "quantity": 2 }]
        }))
        .form([
            ("address", "Jl. Sudirman No. 12"),
            ("phone", "08123456789"),
        ])
        .await
        .assert_redirect_back_with_errors(&["cart"]);

    assert_eq!(Order::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(product.id).await?.stock_etalase, 2);

    Ok(())
}
