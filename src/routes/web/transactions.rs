use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{order_cancellations, returns};
use crate::http::middleware::require_role;
use crate::models::UserRole;

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.post("/pesanan/{order}/cancel", order_cancellations::store);

        route
            .prefix("/admin")
            .middleware(require_role(&[UserRole::Admin, UserRole::Kasir]))
            .group(|route| {
                route.get("/returns", returns::index);
                route.post("/returns", returns::store);
            });
    });
}
