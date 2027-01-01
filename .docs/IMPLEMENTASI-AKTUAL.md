# Referensi Implementasi Aktual — Sembako RS

Dokumen ini menjadi peta perilaku aplikasi berdasarkan source code repository. Apabila potongan tutorial lama tidak sesuai dengan source code aktual, ikuti implementasi dan aturan bisnis dalam dokumen ini.

## Stack dan struktur

- Framework: Laravel for Rust v0.7, Rust edition 2024.
- Database aplikasi dan test: SQLite melalui feature database-sqlite.
- UI: MiniJinja dan Inertia/React/TypeScript.
- Styling/build: Tailwind CSS v4 dan Vite Plus.
- Model: src/models/.
- Domain actions: src/actions/.
- HTTP handlers: src/http/handlers/.
- Route modules: src/routes/web/.
- Integration tests: tests/.

Nama library aplikasi pada Cargo adalah app karena integration test mengimpor model dan action melalui crate app. Migration bersifat forward-only.

## Role

Enum UserRole didefinisikan di src/models/user.rs.

| Enum | Label |
|---|---|
| Admin | Admin |
| Editor | Editor Produk |
| Member | Member |
| Kasir | Kasir |
| Gudang | Petugas Gudang |
| PenataBarang | Penata Barang |
| Kurir | Kurir |
| Manajer | Manajer |

Role default adalah Member. Middleware require_role dan model policy membatasi akses di sisi server. Kondisi tampilan bukan lapisan otorisasi.

## Product dan harga

Field harga yang disimpan adalah price dan member_discount. Tidak ada kolom member_price. Method Product::member_price() menghitung nilai maksimum nol dari price dikurangi member_discount. Product::price_for() menerapkan harga diskon hanya kepada UserRole::Member.

| Konteks | Harga |
|---|---|
| Guest katalog | Harga normal |
| Member katalog | Harga member |
| POS | Harga normal |
| Online member | Harga member |

Harga dihitung ulang dari database saat checkout. Session cart hanya menyimpan product_id dan quantity. Snapshot nama serta harga disimpan pada order_items.

Produk publik harus memiliki published_at. Katalog dan detail publik tidak boleh menampilkan produk draft.

## Stok dan ledger

Product memiliki dua saldo yang berbeda: stock_gudang dan stock_etalase.

| Operasi | Saldo | MovementType |
|---|---|---|
| Penerimaan supplier | Gudang bertambah | In |
| Transfer gudang ke etalase | Gudang berkurang, etalase bertambah | Move |
| Penjualan POS/online | Etalase berkurang | Sale |
| Barang rusak/penyesuaian | Etalase berkurang | Adjustment |
| Pembatalan online pending | Etalase bertambah | Cancel |
| Retur diterima | Gudang bertambah | Return |

Action inventory berada di src/actions/inventory.rs. Update saldo dan insert StockMovement harus terjadi dalam transaksi database yang sama. Kuantitas operasi harus positif. Transfer/adjustment memeriksa ketersediaan saldo dan penambahan saldo memeriksa overflow integer.

Migration 2027_01_02_000000_refine_toko_grosir_schema.rs merename kolom stock yang lama menjadi stock_gudang. Kolom stock_etalase adalah kolom terpisah yang sudah dibuat pada migration awal. Jangan menukar arti dua saldo ini.

## Order dan lifecycle

Enum OrderType adalah Pos dan Online. Enum OrderStatus adalah Pending, Shipping, Completed, Delivered, dan Cancelled. Definisi dan OrderPolicy berada di src/models/order.rs.

| Tipe | Status awal | Transisi | Status selesai |
|---|---|---|---|
| POS | Completed | Tidak ada proses kurir | Completed |
| Online COD | Pending | Shipping lalu Delivered | Delivered |

Online order hanya dapat ditugaskan kepada user ber-role Kurir ketika statusnya Pending. Admin atau kurir yang ditugaskan dapat menjalankan transisi Pending ke Shipping dan Shipping ke Delivered. Ownership dan role diperiksa oleh OrderPolicy serta domain action.

Checkout POS dan online memakai src/actions/orders.rs. Cart dinormalisasi: baris dengan product ID sama digabung sebelum pemeriksaan saldo. ID dan kuantitas wajib positif, produk harus dipublikasikan, saldo etalase harus cukup, dan subtotal/total yang overflow ditolak. Order, order items, saldo stok, dan ledger berada dalam satu transaksi. Session cart hanya dikosongkan setelah transaksi sukses.

## Pembatalan

Pembatalan hanya untuk Online + Pending. Aktor yang berhak adalah pemilik order dengan role Member atau Admin. Status menjadi Cancelled, cancelled_at dan cancel_reason diisi, stok dikembalikan ke stock_etalase, dan MovementType::Cancel dicatat. Pemeriksaan status di dalam transaksi mencegah pengembalian stok dua kali.

## Retur

Retur hanya boleh dicatat Admin atau Kasir dan hanya untuk pasangan berikut:

| Tipe | Status yang memenuhi syarat |
|---|---|
| POS | Completed |
| Online | Delivered |

Produk harus menjadi order item pada order tersebut. Kuantitas harus positif dan total retur per produk tidak boleh melebihi kuantitas pembelian. Barang retur masuk ke stock_gudang untuk diperiksa; tidak langsung ke etalase. Return dan MovementType::Return dicatat dalam transaksi yang sama.

Implementasi saat ini hanya mencatat penerimaan barang retur. Refund uang, pembalikan pembayaran, ongkos kirim, dan payment gateway belum diimplementasikan.

## Laporan

Action laporan berada di src/actions/reports.rs. Pendapatan POS dihitung dari POS Completed; pendapatan online COD dari Online Delivered. Order pending, shipping, dan cancelled tidak masuk pendapatan. Definisi ini adalah asumsi COD saat ini, bukan generalisasi metode pembayaran.

Stok kritis berarti stock_etalase kurang dari atau sama dengan STORE_CRITICAL_STOCK_THRESHOLD. Periode laporan menggunakan STORE_TIMEZONE dan batas waktu awal inklusif serta akhir eksklusif. Field price adalah harga jual, bukan harga pokok; aplikasi belum memiliki valuasi persediaan akuntansi.

## Test dan CI

Test aplikasi saat ini adalah integration/feature tests Laravel for Rust dengan #[laravel::test]. Fixture dibuat menggunakan factory dan request dijalankan melalui Application test harness. src/testing.rs mengaktifkan refresh_database() dan konfigurasi test terisolasi.

Job Rust CI harus menggunakan SQLite karena Cargo hanya mengaktifkan database-sqlite dan .env.example juga memilih SQLite. Jangan mengarahkan test ke database development atau produksi.

Perintah pemeriksaan:

    cargo fmt --check
    cargo check --all-targets
    cargo clippy --all-targets -- -D warnings
    cargo test
    npm run types:check
    npm run check
    npm run build
