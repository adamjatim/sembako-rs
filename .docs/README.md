# Dokumentasi Laravel for Rust — Toko Grosir

Panduan teknis aplikasi Toko Grosir menggunakan Laravel for Rust v0.7, MiniJinja, Inertia/React, TypeScript, dan Tailwind CSS v4.

Dokumentasi diselaraskan dengan source code aktual di repository: src/, database/, resources/, tests/, serta panduan skill di .agents/skills/.

## Referensi utama

- [Referensi Implementasi Aktual](./IMPLEMENTASI-AKTUAL.md) — peta role, harga, stok, lifecycle order, pembatalan, retur, laporan, test, dan CI. Gunakan ini sebagai rujukan lintas bab jika contoh tutorial berbeda dengan implementasi aktif.

## Versi dan stack

- Framework: laravel-rust 0.7 dengan fitur database-sqlite, redis, dan sqs.
- Database aplikasi dan test: SQLite, dengan refresh database terisolasi untuk test.
- Template: MiniJinja dan Inertia/React/TypeScript sesuai area aplikasi.
- Styling: Tailwind CSS v4 dan Vite Plus.
- Model: src/models/ — model, enum, factory, dan policy per domain.
- Domain logic: src/actions/ — transaksi inventory, orders, reports.
- Handler: src/http/handlers/ — handler HTTP tipis dan resource-oriented.
- Route: src/routes/web/ — modul route per area bisnis.
- Test: tests/ — integration/feature tests #[laravel::test].

## Aktor dan role

- Guest — melihat katalog publik dan harga normal.
- Member — harga member, keranjang online, checkout COD, pembatalan order pending miliknya.
- Kasir — POS, struk, pencatatan barang retur.
- Gudang — penerimaan stok dan transfer ke etalase.
- Penata Barang — penyesuaian stok etalase.
- Editor — CRUD dan publikasi produk.
- Kurir — memproses pengiriman order yang ditugaskan.
- Manajer — melihat laporan bisnis.
- Admin — akses operasional sesuai policy, termasuk penugasan kurir.

## Daftar bab

| # | Dokumen | Topik |
|---|---|---|
| 1 | [Setup & Instalasi](01-setup-instalasi.md) | Toolchain, skeleton, SQLite, konfigurasi, frontend |
| 2 | [Routing, Handler, & View](02-routing-handler-view.md) | Router modular, handler, MiniJinja, Tailwind |
| 3 | [Model, Database, & Seeder](03-model-database-seeder.md) | Model, migration forward-only, seeder |
| 4 | [Query, Filter, & Validasi](04-query-filter-validasi.md) | Query string, filter, pagination, validasi |
| 5 | [Autentikasi](05-autentikasi.md) | Register, login, logout, session |
| 6 | [Role, Middleware, & Dashboard](06-role-middleware.md) | UserRole, middleware, policy, dashboard |
| 7 | [Katalog & Harga Member](07-katalog-harga-member.md) | member_discount, harga efektif, produk publik |
| 8 | [Kelola Produk](08-kelola-produk.md) | CRUD, ProductPolicy, publish/unpublish |
| 9 | [Kasir POS](09-kasir-pos.md) | POS cart, checkout, snapshot, struk |
| 10 | [Stok Gudang & Etalase](10-stok-gudang-etalase.md) | Dua saldo stok, inventory actions, ledger |
| 11 | [Pesanan Online & Kurir](11-pesanan-online-kurir.md) | COD checkout, status order, kurir |
| 12 | [Laporan & Dashboard Manajer](12-laporan-dashboard.md) | Pendapatan, produk terlaris, stok kritis |
| 13 | [Pembatalan, Retur, & Transaksi](13-pembatalan-retur-transaksi.md) | Cancel, return, transaction safety |
| 14 | [Testing](14-testing.md) | Test harness, invariant bisnis, CI |

## Prinsip implementasi

1. Mulai dari skeleton resmi dan pertahankan bootstrap aplikasi.
2. Model, enum, factory, dan policy dikelompokkan berdasarkan domain.
3. Handler tipis; logika transaksi multi-tabel berada di src/actions/.
4. Harga dan stok selalu diverifikasi di server.
5. Session cart hanya menyimpan product ID dan quantity.
6. Otorisasi wajib diterapkan di server melalui middleware dan policy.
7. Perubahan saldo stok dan ledger harus atomik.
8. Verifikasi seluruh perubahan dengan cargo test dan GitHub Actions.
