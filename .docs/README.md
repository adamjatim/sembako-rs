# 📘 Dokumentasi Laravel for Rust — Toko Grosir

Panduan teknis pengembangan aplikasi web **Toko Grosir** menggunakan **Laravel for Rust v0.7**, MiniJinja, dan Tailwind CSS v4.

Dokumentasi ini diselaraskan langsung dengan source code aktual di repository ini (`src/`, `database/`, `resources/`, `tests/`), konvensi `.agents/skills/`, serta dokumentasi resmi `laravel-rust` v0.7.

## Versi dan Stack

- **Framework:** `laravel-rust = "0.7"` (target fitur Cargo `database-sqlite`, `redis`, `sqs`)
- **Database pengembangan & test:** SQLite (`storage/app/database.sqlite` dan database terisolasi otomatis per test melalui `refresh_database()`)
- **Template & Styling:** MiniJinja (`resources/views/`) + Tailwind CSS v4 (`resources/css/app.css`) + Vite Plus (`vite.config.ts`)
- **Arsitektur kode:**
  - `src/models/` — model `#[model]`, enum `#[derive(Enum)]`, `#[policy]`, dan `#[factory]` dalam satu file per domain
  - `src/actions/` — operasi bisnis multi-tabel transaksional (`inventory`, `orders`, `reports`)
  - `src/http/handlers/` — handler tipis berorientasi resource (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`)
  - `src/http/middleware/` — middleware `require_role`, `share_context`, dan `HandleInertiaRequests`
  - `src/routes/web/` — definisi route modular per area bisnis
  - `src/config/store.rs` — konfigurasi toko (`STORE_CRITICAL_STOCK_THRESHOLD`, `STORE_TIMEZONE`)

## 🏪 Aktor dan Peran (Role)

Aplikasi menggunakan satu session guard pada tabel `users` dengan enum `UserRole`:

- **Guest** — melihat katalog publik dan harga normal.
- **Member (`member`)** — melihat harga khusus member (`price - member_discount`), mengelola keranjang online, membuat pesanan COD, membatalkan pesanan `pending`.
- **Kasir (`kasir`)** — menjalankan kasir POS, mencetak struk, dan mencatat penerimaan barang retur.
- **Petugas Gudang (`gudang`)** — mencatat barang masuk ke gudang dan memindahkan stok dari gudang ke etalase.
- **Penata Barang (`penata_barang`)** — memantau stok etalase dan mencatat penyesuaian barang rusak/kedaluwarsa.
- **Editor Produk (`editor`)** — mengelola katalog master produk serta status publikasi (`publish`/`unpublish`).
- **Kurir (`kurir`)** — memproses pengiriman pesanan online (`pending` → `shipping` → `delivered`).
- **Manajer (`manajer`)** — membaca ringkasan laporan penjualan, produk terlaris, dan kondisi stok.
- **Admin (`admin`)** — akses penuh seluruh operasional termasuk penugasan kurir.

## 📁 Daftar Bab

| # | File | Isi |
|---|---|---|
| 1 | [01 — Setup & Instalasi](01-setup-instalasi.md) | Toolchain, Laravel CLI, skeleton, SQLite, konfigurasi, frontend |
| 2 | [02 — Routing, Handler, & View](02-routing-handler-view.md) | Modular router, handler, URL helper, MiniJinja, Tailwind v4 |
| 3 | [03 — Model, Database, & Seeder](03-model-database-seeder.md) | Model, policy, factory, forward migration, seeder idempoten |
| 4 | [04 — Query, Filter, & Validasi](04-query-filter-validasi.md) | `#[laravel::query]`, filter kategori dinamis, `Paginator` |
| 5 | [05 — Autentikasi](05-autentikasi.md) | Register, login (`Redirect::intended`), logout, session, `Authenticate` |
| 6 | [06 — Role, Middleware, & Dashboard](06-role-middleware.md) | `UserRole` enum, `require_role`, `share_context`, dashboard berbasis role |
| 7 | [07 — Katalog Harga Member](07-katalog-harga-member.md) | `member_discount`, harga efektif, katalog, detail produk & stok etalase |
| 8 | [08 — Kelola Produk](08-kelola-produk.md) | Fill struct, `ProductPolicy`, CRUD produk, publish sub-resource, proteksi hapus |
| 9 | [09 — Kasir POS](09-kasir-pos.md) | Sub-resource `pos_cart` / `pos_orders` / `pos_receipts`, transaksi atomik, struk |
| 10 | [10 — Stok Gudang & Etalase](10-stok-gudang-etalase.md) | `stock_gudang` vs `stock_etalase`, `actions::inventory`, `StockMovement` |
| 11 | [11 — Pesanan Online & Kurir](11-pesanan-online-kurir.md) | Keranjang online, COD checkout, `OrderPolicy`, penugasan & transisi kurir |
| 12 | [12 — Laporan & Dashboard Manajer](12-laporan-dashboard.md) | `actions::reports`, omzet per kanal, produk terlaris, stok kritis |
| 13 | [13 — Pembatalan, Retur, & Transaksi](13-pembatalan-retur-transaksi.md) | Pembatalan idempoten, retur masuk gudang, `transaction_with_attempts` |
| 14 | [14 — Testing](14-testing.md) | Integration test `#[laravel::test]`, matriks otorisasi, invariant transaksi |

## Prinsip Implementasi

1. **Mulai dari skeleton resmi.** Pertahankan bootstrap di `src/main.rs`, `src/lib.rs`, dan `src/app.rs`.
2. **Satu sumber kebenaran untuk model.** Model, enum domain, `#[policy]`, dan `#[factory]` berada pada satu file di `src/models/`.
3. **Handler tipis, logika transaksi di `src/actions/`.** Operasi multi-tabel yang harus atomik tidak ditulis berulang di handler.
4. **Harga dan stok selalu diverifikasi di server.** Keranjang session hanya menyimpan `product_id` dan `quantity`.
5. **Otorisasi di server.** Selalu padukan middleware route dengan `#[policy]` dan `user.authorize(...)` / `#[validate(authorize(...))]`.
6. **UI functional-first.** Desain bersih tanpa gradasi berlebih, memakai tipografi `tabular-nums` dan indikator status yang ringkas.
7. **Verifikasi otomatis.** Pastikan `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm run check`, dan `npm run build` lulus.
