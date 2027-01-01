# Bab 02 — Routing, Handler, & View

###### [← Sebelumnya: 01 — Setup & Instalasi](./01-setup-instalasi.md) | [Daftar Isi](./README.md) | [Lanjut ke 03: Model, Database, & Seeder →](./03-model-database-seeder.md)

---

## 🎯 Konteks

Bab ini menjelaskan alur dasar request HTTP pada Laravel for Rust v0.7:

**request → router modular (`src/routes/web/`) → handler (`src/http/handlers/`) → view MiniJinja (`resources/views/`) → response HTML**

---

## 🧭 Routing Modular di `src/routes/web/`

Dalam aplikasi besar, menumpuk puluhan route dalam satu file `src/routes/web.rs` cepat membuat kode sulit dibaca. Oleh karena itu, `src/routes/web.rs` hanya membungkus middleware bersama (`share_context`) dan mendelegasikan grup route ke submodul domain:

~~~rust
// src/routes/web.rs
mod admin;
mod auth;
mod catalog;
mod dashboard;
mod inventory;
mod online;
mod pos;
mod reports;
mod transactions;

use laravel::prelude::*;

use crate::http::middleware::share_context;

pub fn routes(route: &mut Router) {
    route.middleware(share_context).group(|route| {
        catalog::routes(route);
        auth::routes(route);
        dashboard::routes(route);
        admin::routes(route);
        pos::routes(route);
        inventory::routes(route);
        online::routes(route);
        transactions::routes(route);
        reports::routes(route);

        route.fallback(async || laravel::abort(404));
    });
}
~~~

Route utama `/` langsung diarahkan ke katalog produk melalui `route.redirect("/", "/katalog");` pada `src/routes/web/catalog.rs`:

~~~rust
use laravel::prelude::*;

use crate::http::handlers::products;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/katalog");
    route.prefix("/katalog").group(|route| {
        route.get("/", products::index);
        route.get("/{product}", products::show);
    });
}
~~~

`src/app.rs` menghubungkan router ini lewat `.with_routing(...)` dan mendaftarkan filter custom MiniJinja `idr` di `.with_views(...)` untuk memformat nilai Rupiah secara konsisten (`Rp68.000`).

---

## 🧩 Handler Resource-Oriented

Konvensi handler pada Laravel for Rust menjaga agar setiap modul hanya memakai kata kerja CRUD standar (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). Jika ada aksi tambahan yang bukan bagian dari tujuh verb tersebut, pisahkan menjadi sub-resource handler tersendiri (misalnya `published_products`, `pos_cart`, `order_cancellations`).

Di dalam template MiniJinja maupun Rust (`route!` dan `redirect!`), tautan selalu mengacu pada path handler, bukan string URI mentah:

~~~html
<a href="{{ route("products::index") }}">Katalog</a>
<a href="{{ route("products::show", product) }}">{{ product.name }}</a>
~~~

Jika suatu hari path `/katalog` diubah, seluruh tautan tetap valid dan compiler Rust maupun test HTTP akan langsung mendeteksi jika ada handler yang berubah nama.

---

## 🎨 Layout MiniJinja & Desain Functional-First

Layout utama berada di `resources/views/layouts/app.html` dan memanfaatkan macro UI bersama dari `resources/views/components/ui.html`.

Prinsip tampilan yang dipakai di `resources/css/app.css` dan seluruh view:

- **Tailwind CSS v4 murni** (`@import 'tailwindcss';` dan `@theme`) tanpa gradasi dekoratif atau komponen UI yang ramai.
- **Palet netral yang tenang**: latar `#f6f6f4`, kartu putih `panel` dengan border `1px` (`border-zinc-200`), teks utama `#18181b`, dan aksen tunggal solid `#18181b` untuk tombol aksi utama.
- **Status semantik terkendali**: badge warna lembut hanya dipakai ketika membawa informasi status nyata (misalnya `Menunggu`, `Dikirim`, `Selesai`, `Dibatalkan`, `Habis`, `Kritis`).
- **Angka sejajar (`tabular-nums`)**: setiap harga Rupiah, SKU, stok, dan kolom angka tabel menggunakan `tabular-nums` agar mudah dipindai oleh kasir, petugas gudang, dan manajer.
- **Banner flash terpusat**: `flash_banners()` di `layouts/app.html` menampilkan pesan `session("status")` dan `session("error")` secara konsisten di bagian atas setiap halaman.

---

## 🚀 Verifikasi

~~~bash
cargo check --all-targets
cargo run -- route:list
npm run build
~~~

Buka `http://127.0.0.1:8000` — browser otomatis diarahkan ke `/katalog`.
