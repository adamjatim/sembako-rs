use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{
    etalase, etalase_adjustments, etalase_transfers, gudang, gudang_receipts, stock_history,
};
use crate::http::middleware::require_role;
use crate::models::UserRole;

pub fn routes(route: &mut Router) {
    route
        .prefix("/gudang")
        .middleware(Authenticate)
        .middleware(require_role(&[UserRole::Gudang, UserRole::Admin]))
        .group(|route| {
            route.get("/", gudang::index);
            route.post("/receipts", gudang_receipts::store);
            route.post("/transfers", etalase_transfers::store);
        });

    route
        .prefix("/etalase")
        .middleware(Authenticate)
        .middleware(require_role(&[UserRole::PenataBarang, UserRole::Admin]))
        .group(|route| {
            route.get("/", etalase::index);
            route.post("/adjustments", etalase_adjustments::store);
        });

    route
        .prefix("/stok")
        .middleware(Authenticate)
        .middleware(require_role(&[
            UserRole::Gudang,
            UserRole::PenataBarang,
            UserRole::Admin,
        ]))
        .group(|route| {
            route.get("/riwayat", stock_history::index);
        });
}
