use app::actions::reports;
use app::models::{Order, OrderItem, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn manager_reports_enforce_roles_and_aggregate_settled_orders(
    app: Application,
) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let manajer = User::factory().manajer().create().await?;
    let courier = User::factory().kurir().create().await?;
    let product = create!(Product::factory() {
        name: "Beras Super 5kg",
        stock_etalase: 4,
    })
    .await?;

    app.get("/manajer").await.assert_redirect_to("/login");
    app.get("/manajer").acting_as(&member).await.assert_forbidden();

    let pos_order = create!(Order::factory() {
        user: &manajer,
        total: 100_000,
    })
    .await?;
    create!(OrderItem::factory() {
        order: &pos_order,
        product: &product,
        product_name: &product.name,
        price: 50_000,
        quantity: 2,
        subtotal: 100_000,
    })
    .await?;

    let delivered_online = create!(Order::factory().delivered(&courier) {
        user: &member,
        total: 50_000,
    })
    .await?;
    create!(OrderItem::factory() {
        order: &delivered_online,
        product: &product,
        product_name: &product.name,
        price: 50_000,
        quantity: 1,
        subtotal: 50_000,
    })
    .await?;

    // Order pending & cancelled tidak boleh masuk omzet
    create!(Order::factory().online() {
        user: &member,
        total: 200_000,
    })
    .await?;
    create!(Order::factory().cancelled("Batal") {
        user: &member,
        total: 300_000,
    })
    .await?;

    let (start, end) = reports::today_range("Asia/Jakarta")?;
    let summary = reports::sales_summary(start, end).await?;
    assert_eq!(summary.pos_revenue, 100_000);
    assert_eq!(summary.online_revenue, 50_000);
    assert_eq!(summary.total_revenue, 150_000);
    assert_eq!(summary.total_orders, 2);

    app.get("/manajer")
        .acting_as(&manajer)
        .await
        .assert_ok()
        .assert_view_is("manager.index")
        .assert_see("Rp150.000")
        .assert_see("Beras Super 5kg");

    app.get("/manajer/laporan/penjualan?period=today")
        .acting_as(&manajer)
        .await
        .assert_ok()
        .assert_view_is("manager.sales");

    app.get("/manajer/laporan/produk-terlaris?period=today")
        .acting_as(&manajer)
        .await
        .assert_ok()
        .assert_view_is("manager.top_products");

    app.get("/manajer/laporan/stok?critical_only=true")
        .acting_as(&manajer)
        .await
        .assert_ok()
        .assert_view_is("manager.stock")
        .assert_see("Beras Super 5kg");

    Ok(())
}
