use app::models::{MovementType, Product, StockMovement, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn authorization_matrix_for_admin_products(app: Application) -> laravel::Result<()> {
    let member = User::factory().member().create().await?;
    let kasir = User::factory().kasir().create().await?;
    let editor = User::factory().editor().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get("/admin/products")
        .await
        .assert_redirect_to("/login");
    app.get("/admin/products")
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.get("/admin/products")
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    app.get("/admin/products")
        .acting_as(&editor)
        .await
        .assert_ok();
    app.get("/admin/products")
        .acting_as(&admin)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn editor_can_create_update_publish_and_validate_products(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.post("/admin/products")
        .acting_as(&editor)
        .from("/admin/products/create")
        .form([
            ("sku", "NEW-01"),
            ("name", "Minyak Kelapa 1L"),
            ("category", "Sembako"),
            ("price", "20000"),
            ("member_discount", "20000"),
        ])
        .await
        .assert_redirect_back_with_errors(&["member_discount"]);

    app.post("/admin/products")
        .acting_as(&editor)
        .form([
            ("sku", "NEW-01"),
            ("name", "Minyak Kelapa 1L"),
            ("category", "Sembako"),
            ("price", "20000"),
            ("member_discount", "2000"),
        ])
        .await
        .assert_redirect_to("/admin/products");

    let product = Product::first_where(Product::sku.eq("NEW-01"))
        .await?
        .expect("product should be created");
    assert!(product.published_at.is_none());
    assert_eq!(product.stock_gudang, 0);
    assert_eq!(product.stock_etalase, 0);

    app.post(format!("/admin/products/{}/publish", product.id))
        .acting_as(&editor)
        .from("/admin/products")
        .await
        .assert_redirect_back();

    let published = Product::find_or_fail(product.id).await?;
    assert!(published.published_at.is_some());

    app.patch(format!("/admin/products/{}", product.id))
        .acting_as(&editor)
        .form([
            ("sku", "NEW-01"),
            ("name", "Minyak Kelapa Murni 1L"),
            ("category", "Sembako"),
            ("price", "22000"),
            ("member_discount", "2500"),
        ])
        .await
        .assert_redirect_to("/admin/products");

    let updated = Product::find_or_fail(product.id).await?;
    assert_eq!(updated.name, "Minyak Kelapa Murni 1L");
    assert_eq!(updated.price, 22_000);

    Ok(())
}

#[laravel::test]
async fn deleting_product_with_history_is_blocked_cleanly(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let unused = Product::factory().create().await?;
    let used = Product::factory().create().await?;

    create!(StockMovement {
        product: &used,
        r#type: MovementType::In,
        quantity: 5,
        to_location: Some("gudang"),
        user_id: Some(admin.id),
        created_at: laravel::now(),
    })
    .await?;

    app.delete(format!("/admin/products/{}", unused.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");
    app.assert_model_missing(&unused).await;

    app.delete(format!("/admin/products/{}", used.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products")
        .assert_session_present("error");
    app.assert_model_exists(&used).await;

    Ok(())
}
