use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{
    courier_assignments, courier_deliveries, courier_shipments, online_cart, orders,
};
use crate::http::middleware::require_role;
use crate::models::UserRole;

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route
            .prefix("/keranjang")
            .middleware(require_role(&[UserRole::Member]))
            .group(|route| {
                route.get("/", online_cart::show);
                route.post("/items", online_cart::store);
                route.patch("/items", online_cart::update);
                route.delete("/items/{product_id}", online_cart::destroy);
            });

        route
            .get("/pesanan", orders::index)
            .middleware(require_role(&[
                UserRole::Member,
                UserRole::Kurir,
                UserRole::Kasir,
                UserRole::Manajer,
                UserRole::Admin,
            ]));

        // Satu route detail dipakai bersama; OrderPolicy::view memvalidasi akses per role dan kepemilikan.
        route.get("/pesanan/{order}", orders::show);

        route
            .prefix("/pesanan")
            .middleware(require_role(&[UserRole::Member]))
            .group(|route| {
                route.post("/checkout", orders::store);
            });

        route
            .prefix("/kurir")
            .middleware(require_role(&[UserRole::Kurir, UserRole::Admin]))
            .group(|route| {
                route.post("/pesanan/{order}/shipping", courier_shipments::store);
                route.post("/pesanan/{order}/delivered", courier_deliveries::store);
            });

        route
            .prefix("/admin")
            .middleware(require_role(&[UserRole::Admin]))
            .group(|route| {
                route.post("/pesanan/{order}/kurir", courier_assignments::store);
            });
    });
}
