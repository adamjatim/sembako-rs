# Bab 03 — Model, Database, & Seeder

###### [← Sebelumnya: 02 — Routing, Handler, & View](./02-routing-handler-view.md) | [Daftar Isi](./README.md) | [Lanjut ke 04: Query, Filter, & Validasi →](./04-query-filter-validasi.md)

---

## 🎯 Konteks

Bab ini membangun fondasi data produk menggunakan `#[model]`, `#[policy]`, dan `#[factory]` pada `src/models/product.rs`, migration forward-only di `database/migrations/`, serta seeder idempoten di `database/seeders/`.

---

## 🧱 Konvensi Satu File per Domain di `src/models/`

Sesuai konvensi `laravel-rust`, setiap model menyimpan **enum terkait**, **struct model (`#[model]`)**, **authorization policy (`#[policy]`)**, dan **factory (`#[factory]`)** di file yang sama, berurutan dari atas ke bawah:

1. Enum domain (jika ada)
2. Struct model + method domain + relasi (`#[has_many]`, `#[belongs_to]`)
3. Policy (`#[policy]`)
4. Factory (`#[factory]`)

Lalu seluruh simbol publik diekspor ulang dari `src/models/mod.rs`.

Pada `src/models/product.rs`:

~~~rust
use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{OrderItem, Return, StockMovement, User, UserRole};

#[model]
pub struct Product {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category: Option<String>,
    pub price: i64,
    #[default]
    pub member_discount: i64,
    #[default]
    pub stock_gudang: i64,
    #[default]
    pub stock_etalase: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub order_items: HasMany<OrderItem>,
    #[has_many]
    pub stock_movements: HasMany<StockMovement>,
    #[has_many]
    pub returns: HasMany<Return>,
}
~~~

Catatan penting:

- `#[model]` otomatis menurunkan `Clone`, `Debug`, dan `Serialize` — jangan menuliskan derive tersebut dua kali.
- Kolom yang memiliki default database (`member_discount`, `stock_gudang`, `stock_etalase`) wajib diberi `#[default]` agar dapat dihilangkan atau diisi bertahap di `create!`.
- Relasi di Laravel for Rust tidak pernah di-lazy-load; gunakan `.with(...)` saat membaca daftar atau `.load(...)` untuk model yang sudah ada.

---

## 🗄️ Migration Forward-Only

Migration di `database/migrations/` berupa fungsi `pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()>` yang dikompilasi ke binary lewat `laravel::db::migrations!(fn migrations = "database/migrations");` di `src/app.rs`.

Migration bersifat **forward-only** (tidak ada `down()` atau rollback). Perubahan lanjutan atas skema yang sudah ada dibuat sebagai file migration baru—misalnya `database/migrations/2027_01_02_000000_refine_toko_grosir_schema.rs` yang merename kolom `stock` menjadi `stock_gudang` serta menambahkan index kueri pada `products`, `orders`, dan `stock_movements`:

~~~rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            table.rename_column("stock", "stock_gudang");
            table.index(["published_at", "category"]);
            table.index(["stock_etalase"]);
        })
        .await?;

    // ... alter orders dan stock_movements
    Ok(())
}
~~~

---

## 🌱 Seeder Idempoten

Seeder ditulis sebagai fungsi `#[seeder]` di `database/seeders/`. Dengan memakai `Product::upsert` terhadap kunci unik `Product::sku`, seeder aman dijalankan berulang kali tanpa gagal akibat duplicate constraint:

~~~rust
use laravel::db::seeder;
use laravel::model::row;

use crate::models::Product;

#[seeder]
pub async fn products() -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    let items = [
        ("BRS-5KG", "Beras Premium 5kg", Some("Sembako"), 68_000, 3_000, 40, 25, Some(now)),
        // ... produk contoh lain termasuk item draft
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
~~~

Perhatikan bahwa seeder mengisi baik `stock_gudang` maupun `stock_etalase` pada produk yang dipublikasikan agar alur katalog, POS kasir, dan pesanan online dapat langsung diuji setelah `laravel migrate:fresh --seed`.

> **Catatan teknis:** tuple kolom yang diperbarui pada `Product::upsert` mendukung maksimal 6 kolom; untuk kolom lebih banyak atau kondisional, gunakan `db::table("products").upsert(...)` atau `Product::update_or_create`.

Jalankan seeder:

~~~bash
laravel migrate
laravel db:seed
# atau hanya seeder produk:
laravel db:seed products
~~~
