use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{pos_cart, pos_orders, pos_receipts};
use crate::http::middleware::require_role;
use crate::models::UserRole;

pub fn routes(route: &mut Router) {
    route
        .prefix("/kasir")
        .middleware(Authenticate)
        .middleware(require_role(&[UserRole::Kasir, UserRole::Admin]))
        .group(|route| {
            route.get("/", pos_orders::index);
            route.post("/cart/items", pos_cart::store);
            route.patch("/cart/items", pos_cart::update);
            route.delete("/cart/items/{product_id}", pos_cart::destroy);
            route.get("/checkout", pos_orders::create);
            route.post("/checkout", pos_orders::store);
            route.get("/struk/{order}", pos_receipts::show);
        });
}
