use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::manager_report;
use crate::http::middleware::require_role;
use crate::models::UserRole;

pub fn routes(route: &mut Router) {
    route
        .prefix("/manajer")
        .middleware(Authenticate)
        .middleware(require_role(&[UserRole::Manajer, UserRole::Admin]))
        .group(|route| {
            route.get("/", manager_report::index);
            route.get("/laporan/penjualan", manager_report::sales);
            route.get("/laporan/produk-terlaris", manager_report::top_products);
            route.get("/laporan/stok", manager_report::stock);
        });
}
