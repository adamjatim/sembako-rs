use app::models::{Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn root_redirects_to_catalog(app: Application) {
    app.get("/").await.assert_redirect_to("/katalog");
}

#[laravel::test]
async fn catalog_shows_published_products_and_member_pricing(
    app: Application,
) -> laravel::Result<()> {
    let beras = create!(Product::factory() {
        sku: "BRS-TEST",
        name: "Beras Pandan Wangi",
        category: Some("Sembako"),
        price: 70_000,
        member_discount: 5_000,
        stock_gudang: 40,
        stock_etalase: 15,
    })
    .await?;

    let draft = Product::factory().draft().create().await?;

    app.get("/katalog")
        .await
        .assert_ok()
        .assert_view_is("products.index")
        .assert_see("Beras Pandan Wangi")
        .assert_see("Rp70.000")
        .assert_dont_see(&draft.name);

    let member = User::factory().member().create().await?;
    app.get("/katalog")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_see("Rp65.000")
        .assert_see("Rp70.000");

    app.get(format!("/katalog/{}", beras.id))
        .await
        .assert_ok()
        .assert_view_is("products.show")
        .assert_see("15 unit")
        .assert_dont_see("40 unit");

    app.get(format!("/katalog/{}", draft.id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn catalog_supports_search_and_category_filtering(app: Application) -> laravel::Result<()> {
    create!(Product::factory() {
        sku: "SMK-1",
        name: "Gula Merah Organik",
        category: Some("Sembako"),
    })
    .await?;

    create!(Product::factory() {
        sku: "MNM-1",
        name: "Teh Melati Botol",
        category: Some("Minuman"),
    })
    .await?;

    app.get("/katalog?search=SMK-1")
        .await
        .assert_ok()
        .assert_see("Gula Merah Organik")
        .assert_dont_see("Teh Melati Botol");

    app.get("/katalog?category=Minuman")
        .await
        .assert_ok()
        .assert_see("Teh Melati Botol")
        .assert_dont_see("Gula Merah Organik");

    Ok(())
}
