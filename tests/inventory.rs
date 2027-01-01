use app::models::{MovementType, Product, StockMovement, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn inventory_routes_enforce_roles(app: Application) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let gudang = User::factory().gudang().create().await?;
    let penata = User::factory().penata_barang().create().await?;

    app.get("/gudang").await.assert_redirect_to("/login");
    app.get("/gudang").acting_as(&member).await.assert_forbidden();
    app.get("/gudang").acting_as(&penata).await.assert_forbidden();
    app.get("/gudang").acting_as(&gudang).await.assert_ok();

    app.get("/etalase").acting_as(&gudang).await.assert_forbidden();
    app.get("/etalase").acting_as(&penata).await.assert_ok();

    app.get("/stok/riwayat").acting_as(&member).await.assert_forbidden();
    app.get("/stok/riwayat").acting_as(&gudang).await.assert_ok();
    app.get("/stok/riwayat").acting_as(&penata).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn gudang_and_etalase_stock_flows_update_balances_and_ledger(
    app: Application,
) -> laravel::Result<()> {
    let gudang = User::factory().gudang().create().await?;
    let penata = User::factory().penata_barang().create().await?;
    let product = Product::factory().with_gudang(5).with_etalase(2).create().await?;

    app.post("/gudang/receipts")
        .acting_as(&gudang)
        .from("/gudang")
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "10"),
            ("note", "Supplier A"),
        ])
        .await
        .assert_redirect_back();

    let after_receive = Product::find_or_fail(product.id).await?;
    assert_eq!(after_receive.stock_gudang, 15);
    assert_eq!(after_receive.stock_etalase, 2);

    app.post("/gudang/transfers")
        .acting_as(&gudang)
        .from("/gudang")
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "99"),
        ])
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    app.post("/gudang/transfers")
        .acting_as(&gudang)
        .from("/gudang")
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "6"),
            ("note", "Isi rak"),
        ])
        .await
        .assert_redirect_back();

    let after_move = Product::find_or_fail(product.id).await?;
    assert_eq!(after_move.stock_gudang, 9);
    assert_eq!(after_move.stock_etalase, 8);

    app.post("/etalase/adjustments")
        .acting_as(&penata)
        .from("/etalase")
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "20"),
        ])
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    app.post("/etalase/adjustments")
        .acting_as(&penata)
        .from("/etalase")
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("quantity", "3"),
            ("note", "Kemasan penyok"),
        ])
        .await
        .assert_redirect_back();

    let after_adjust = Product::find_or_fail(product.id).await?;
    assert_eq!(after_adjust.stock_etalase, 5);

    let movements = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .order_by(StockMovement::id.asc())
        .get()
        .await?;
    assert_eq!(movements.len(), 3);
    assert_eq!(movements[0].r#type, MovementType::In);
    assert_eq!(movements[1].r#type, MovementType::Move);
    assert_eq!(movements[2].r#type, MovementType::Adjustment);

    app.get("/stok/riwayat")
        .acting_as(&gudang)
        .await
        .assert_ok()
        .assert_view_is("stock_history.index")
        .assert_see(&product.name)
        .assert_see(&product.sku);

    Ok(())
}


#[laravel::test]
async fn inventory_rejects_zero_and_negative_quantities(app: Application) -> laravel::Result<()> {
    let gudang = User::factory().gudang().create().await?;
    let penata = User::factory().penata_barang().create().await?;
    let product = Product::factory().with_gudang(10).with_etalase(5).create().await?;

    for quantity in ["0", "-1"] {
        app.post("/gudang/receipts")
            .acting_as(&gudang)
            .from("/gudang")
            .form([
                ("product_id", product.id.to_string().as_str()),
                ("quantity", quantity),
            ])
            .await
            .assert_redirect_back_with_errors(&["quantity"]);

        app.post("/gudang/transfers")
            .acting_as(&gudang)
            .from("/gudang")
            .form([
                ("product_id", product.id.to_string().as_str()),
                ("quantity", quantity),
            ])
            .await
            .assert_redirect_back_with_errors(&["quantity"]);

        app.post("/etalase/adjustments")
            .acting_as(&penata)
            .from("/etalase")
            .form([
                ("product_id", product.id.to_string().as_str()),
                ("quantity", quantity),
            ])
            .await
            .assert_redirect_back_with_errors(&["quantity"]);
    }

    let unchanged = Product::find_or_fail(product.id).await?;
    assert_eq!(unchanged.stock_gudang, 10);
    assert_eq!(unchanged.stock_etalase, 5);
    assert_eq!(
        StockMovement::query()
            .filter(StockMovement::product_id.eq(product.id))
            .count()
            .await?,
        0
    );

    Ok(())
}
