use app::models::{MovementType, Order, OrderItem, OrderStatus, OrderType, Product, StockMovement, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn authorization_matrix_for_kasir_pos(app: Application) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let gudang = User::factory().gudang().create().await?;
    let kasir = User::factory().kasir().create().await?;

    app.get("/kasir").await.assert_redirect_to("/login");
    app.get("/kasir").acting_as(&member).await.assert_forbidden();
    app.get("/kasir").acting_as(&gudang).await.assert_forbidden();
    app.get("/kasir")
        .acting_as(&kasir)
        .await
        .assert_ok()
        .assert_view_is("kasir.index");

    Ok(())
}

#[laravel::test]
async fn pos_checkout_is_atomic_when_second_item_exceeds_etalase_stock(
    app: Application,
) -> laravel::Result<()> {
    let kasir = User::factory().kasir().create().await?;
    let first = Product::factory().with_etalase(10).with_gudang(20).create().await?;
    let second = Product::factory().with_etalase(1).with_gudang(20).create().await?;

    app.post("/kasir/checkout")
        .acting_as(&kasir)
        .from("/kasir/checkout")
        .with_session(json!({
            "pos_cart": [
                { "product_id": first.id, "quantity": 2 },
                { "product_id": second.id, "quantity": 5 }
            ]
        }))
        .await
        .assert_redirect_back_with_errors(&["cart"]);

    assert_eq!(Order::query().count().await?, 0);
    assert_eq!(OrderItem::query().count().await?, 0);
    assert_eq!(StockMovement::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(first.id).await?.stock_etalase, 10);
    assert_eq!(Product::find_or_fail(second.id).await?.stock_etalase, 1);

    Ok(())
}

#[laravel::test]
async fn kasir_can_checkout_pos_order_and_view_receipt(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().kasir().create().await?;
    let product = create!(Product::factory() {
        price: 30_000,
        member_discount: 5_000,
        stock_gudang: 20,
        stock_etalase: 8,
    })
    .await?;

    let add = app
        .post("/kasir/cart/items")
        .acting_as(&kasir)
        .form([("product_id", product.id.to_string().as_str())])
        .await;
    add.assert_redirect_to("/kasir");

    let checkout = app
        .post("/kasir/checkout")
        .acting_as(&kasir)
        .with_cookies_from(&add)
        .await;

    let order = Order::query()
        .filter(Order::user_id.eq(kasir.id))
        .first_or_fail()
        .await?;

    assert_eq!(order.order_type, OrderType::Pos);
    assert_eq!(order.status, OrderStatus::Completed);
    assert_eq!(order.total, 30_000);
    assert!(order.order_number.as_deref().is_some_and(|n| n.starts_with("POS-")));
    checkout.assert_redirect_to(format!("/kasir/struk/{}", order.id));

    let refreshed = Product::find_or_fail(product.id).await?;
    assert_eq!(refreshed.stock_etalase, 7);
    assert_eq!(refreshed.stock_gudang, 20);

    let movement = StockMovement::first_where(StockMovement::product_id.eq(product.id))
        .await?
        .expect("sale movement should exist");
    assert_eq!(movement.r#type, MovementType::Sale);
    assert_eq!(movement.quantity, 1);

    app.get(format!("/kasir/struk/{}", order.id))
        .acting_as(&kasir)
        .await
        .assert_ok()
        .assert_view_is("kasir.receipt")
        .assert_see("Rp30.000");

    let member = User::factory().member().create().await?;
    app.get(format!("/kasir/struk/{}", order.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    Ok(())
}
