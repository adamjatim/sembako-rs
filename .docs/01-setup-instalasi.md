# Bab 01 — Setup & Instalasi

###### [← Kembali ke Daftar Isi](./README.md) | [Lanjut ke 02: Routing, Handler, & View →](./02-routing-handler-view.md)

---

## 🎯 Tujuan Bab

Bab ini menyiapkan lingkungan pengembangan aplikasi **Toko Grosir** berbasis **Laravel for Rust v0.7** dengan database SQLite dan toolchain frontend Vite Plus + Tailwind CSS v4.

Di akhir bab, target kita:

- Rust, Node.js, dan Laravel CLI terpasang dan dikenali terminal.
- Proyek menggunakan konfigurasi `laravel-rust` v0.7 dengan driver `database-sqlite`.
- File `.env` dan konfigurasi toko (`STORE_CRITICAL_STOCK_THRESHOLD`, `STORE_TIMEZONE`) siap dipakai.
- Migrasi dan seeder berhasil dijalankan.
- Aplikasi dan aset frontend berjalan di **http://127.0.0.1:8000**.

> **Prinsip penting:** mulai dari skeleton resmi. Jangan menulis ulang bootstrap `src/main.rs`, `src/lib.rs`, atau `src/app.rs` secara manual di luar pola `Application::configure()`.

---

## 🔧 Prasyarat

### Git dan Rust 1.99+

Laravel for Rust v0.7 membutuhkan Rust **1.99 atau lebih baru**. Periksa versi aktif:

~~~bash
rustc --version
cargo --version
~~~

Pada Windows, target default `x86_64-pc-windows-msvc` memerlukan **Visual Studio Build Tools** dengan workload *Desktop development with C++*. MSYS2 UCRT64 bersifat opsional dan hanya relevan jika Anda sengaja mengompilasi dengan target `x86_64-pc-windows-gnu`.

### Node.js

Ikuti rentang `engines` pada `package.json` (`^22.18.0 || ^24.11.0 || >=26.0.0`) untuk menjalankan Vite Plus dan Tailwind CSS v4:

~~~bash
node --version
npm --version
~~~

> **Catatan Windows PowerShell:** jika kebijakan eksekusi skrip memblokir `npm.ps1`, gunakan `npm.cmd` (misalnya `npm.cmd run check` atau `npm.cmd run build`).

### Laravel CLI

Pasang Laravel CLI resmi (bukan installer PHP lama):

- **Linux / macOS:** `curl -fsSL https://laravel.com/install.sh | sh`
- **Windows PowerShell:** `powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"`

Verifikasi dengan `laravel --version`. Jika CLI belum terpasang di PATH, semua perintah artisan/console tetap dapat dijalankan langsung melalui `cargo run -- <command>`.

---

## 🆕 Membuat Proyek & Struktur Direktori

Skeleton proyek dibuat melalui:

~~~bash
laravel new toko-grosir --rust
cd toko-grosir
~~~

Struktur utama aplikasi Toko Grosir:

~~~text
lara-rust-7/
├── .env
├── .env.example
├── Cargo.toml
├── package.json
├── vite.config.ts
├── build.rs
├── database/
│   ├── migrations/
│   ├── schema/
│   └── seeders/
├── resources/
│   ├── css/app.css
│   ├── js/
│   └── views/
├── src/
│   ├── actions/          # Operasi domain multi-tabel (inventory, orders, reports)
│   ├── config/           # Konfigurasi bertipe (cors, database, services, store)
│   ├── console/          # Console command dan schedule
│   ├── events/
│   ├── http/
│   │   ├── handlers/     # Handler tipis berorientasi resource
│   │   └── middleware/   # Middleware role, share_context, Inertia
│   ├── listeners/
│   ├── models/           # Model, Enum, Policy, dan Factory per file
│   ├── routes/           # web.rs + web/*.rs, api.rs, channels.rs
│   ├── app.rs            # Application::configure()
│   ├── lib.rs
│   ├── main.rs
│   └── testing.rs
└── tests/                # Integration & feature test (#[laravel::test])
~~~

Perhatikan bahwa `[lib] name = "app"` di `Cargo.toml` wajib dipertahankan agar seluruh file di `tests/` dapat mengimpor `app::models::*` dan `app::actions::*`.

---

## 🗄️ Konfigurasi Cargo, SQLite, dan `.env`

### 1. Dependensi di `Cargo.toml`

Aktifkan driver SQLite pada `laravel-rust`:

~~~toml
[dependencies]
laravel-rust = { version = "0.7", features = ["database-sqlite", "redis", "sqs"] }
~~~

### 2. Konfigurasi `.env` dan `src/config/store.rs`

Atur variabel lingkungan pada `.env` (mengikuti template `.env.example`):

~~~env
APP_NAME="Toko Grosir"
APP_ENV=local
APP_DEBUG=true
APP_URL=http://localhost:8000

APP_LOCALE=en
APP_FALLBACK_LOCALE=en

STORE_CRITICAL_STOCK_THRESHOLD=10
STORE_TIMEZONE=Asia/Jakarta

DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
~~~

Di `src/config/database.rs`, cukup delegasikan pembacaan environment ke `Database::from_env(env)`:

~~~rust
use laravel::config::database::Database;
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    Database::from_env(env)
}
~~~

Untuk ambang batas stok kritis dan zona waktu laporan bisnis, proyek mendefinisikan section konfigurasi khusus di `src/config/store.rs`:

~~~rust
use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Store {
    #[env("STORE_CRITICAL_STOCK_THRESHOLD", default = 10)]
    pub critical_stock_threshold: i64,

    #[env("STORE_TIMEZONE", default = "Asia/Jakarta")]
    pub timezone: String,
}
~~~

---

## 🎨 Frontend: Tailwind CSS v4 & Vite Plus

Aplikasi Toko Grosir menggunakan **MiniJinja** (`resources/views/`) untuk rendering halaman HTML di sisi server dan **Tailwind CSS v4** (`resources/css/app.css`) yang dibundel oleh **Vite Plus** (`vite.config.ts`).

Entry point di `vite.config.ts` mendaftarkan baik aset Inertia bawaan skeleton maupun CSS langsung untuk view MiniJinja:

~~~ts
laravel({
    input: ['resources/js/app.tsx', 'resources/css/app.css'],
    refresh: ['resources/views/**'],
    detectTls: false,
}),
~~~

Pastikan dependensi frontend terpasang sebelum build atau menjalankan server dev:

~~~bash
npm install
npm run build
~~~

---

## 🚀 Migrasi, Seeder, dan Menjalankan Aplikasi

Jalankan migrasi dan seeder bawaan proyek:

~~~bash
laravel migrate --seed
# atau rebuild lokal dari awal:
laravel migrate:fresh --seed
~~~

Jalankan mode pengembangan (server Rust, queue worker, dan Vite hot reload):

~~~bash
npm run dev
~~~

Atau jalankan server Rust saja setelah `npm run build`:

~~~bash
cargo run
~~~

Untuk memeriksa seluruh route yang terdaftar:

~~~bash
laravel route:list
~~~

---

## 🧪 Pemeriksaan Dasar

~~~bash
cargo check --all-targets
cargo clippy --all-targets
cargo fmt --check
cargo test
npm run check
npm run types:check
npm run build
~~~
