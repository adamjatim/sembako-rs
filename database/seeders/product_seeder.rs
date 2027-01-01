use laravel::db::seeder;
use laravel::model::row;

use crate::models::Product;

#[seeder]
pub async fn products() -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    let items = [
        // --- Sembako ---
        ("BRS-5KG", "Beras Premium 5kg", Some("Sembako"), 68_000, 3_000, 40, 25, Some(now)),
        ("BRS-10KG", "Beras Medium 10kg", Some("Sembako"), 125_000, 5_000, 20, 12, Some(now)),
        ("MYK-2L", "Minyak Goreng 2L", Some("Sembako"), 34_000, 1_500, 30, 20, Some(now)),
        ("MYK-1L", "Minyak Goreng 1L", Some("Sembako"), 17_500, 500, 45, 30, Some(now)),
        ("GLA-1KG", "Gula Pasir 1kg", Some("Sembako"), 17_500, 1_000, 35, 25, Some(now)),
        ("TPG-1KG", "Tepung Terigu 1kg", Some("Sembako"), 12_500, 500, 30, 20, Some(now)),
        ("TLR-1KG", "Telur Ayam Negeri 1kg", Some("Sembako"), 28_000, 1_000, 15, 8, Some(now)),
        ("MIE-GRG", "Mie Instan Goreng (Isi 5)", Some("Sembako"), 15_000, 500, 60, 40, Some(now)),
        ("MIE-KUAH", "Mie Instan Soto (Isi 5)", Some("Sembako"), 14_500, 500, 55, 35, Some(now)),
        // --- Bumbu Dapur ---
        ("GRM-500G", "Garam Dapur Beryodium 500g", Some("Bumbu Dapur"), 5_000, 0, 70, 45, Some(now)),
        ("KCP-550ML", "Kecap Manis Refill 550ml", Some("Bumbu Dapur"), 22_000, 1_000, 30, 18, Some(now)),
        ("SAUS-335ML", "Saus Sambal Ekstra Pedas 335ml", Some("Bumbu Dapur"), 16_000, 1_000, 40, 20, Some(now)),
        ("KLD-100G", "Kaldu Ayam Bubuk 100g", Some("Bumbu Dapur"), 6_500, 0, 80, 50, Some(now)),
        ("MRG-200G", "Margarin Serbaguna 200g", Some("Bumbu Dapur"), 8_000, 500, 45, 22, Some(now)),
        // --- Minuman ---
        ("KPI-165G", "Kopi Bubuk Hitam 165g", Some("Minuman"), 14_000, 1_000, 40, 24, Some(now)),
        ("TEH-25", "Teh Celup Isi 25 Kantong", Some("Minuman"), 7_500, 500, 50, 30, Some(now)),
        ("SKM-370G", "Kental Manis Putih Kaleng 370g", Some("Minuman"), 12_500, 500, 35, 18, Some(now)),
        ("UHT-1L", "Susu UHT Full Cream 1L", Some("Minuman"), 19_000, 1_000, 12, 6, Some(now)),
        ("AIR-600ML", "Air Mineral Botol 600ml", Some("Minuman"), 3_500, 0, 90, 60, Some(now)),
        // --- Rumah Tangga ---
        ("SBN-CUCI", "Sabun Cuci Piring Jeruk Nipis 750ml", Some("Rumah Tangga"), 13_500, 500, 30, 18, Some(now)),
        ("DTR-800G", "Deterjen Bubuk 800g", Some("Rumah Tangga"), 18_500, 1_000, 25, 15, Some(now)),
        ("SBN-MND", "Sabun Mandi Cair Refill 450ml", Some("Rumah Tangga"), 21_000, 1_000, 20, 12, Some(now)),
        ("SHP-170ML", "Sampo Anti Ketombe 170ml", Some("Rumah Tangga"), 19_500, 1_000, 15, 5, Some(now)),
        ("PST-190G", "Pasta Gigi Fresh Mint 190g", Some("Rumah Tangga"), 11_000, 500, 40, 24, Some(now)),
        ("TSU-250", "Tisu Wajah 250 Lembar", Some("Rumah Tangga"), 10_500, 500, 50, 0, None),
    ]
    .map(
        |(sku, name, category, price, member_discount, stock_gudang, stock_etalase, published_at)| {
            row!(Product {
                sku,
                name,
                category,
                price,
                member_discount,
                stock_gudang,
                stock_etalase,
                published_at,
            })
        },
    );

    Product::upsert(
        items,
        [Product::sku],
        (
            Product::name,
            Product::category,
            Product::price,
            Product::member_discount,
            Product::stock_gudang,
            Product::stock_etalase,
        ),
    )
    .await?;

    Ok(())
}
