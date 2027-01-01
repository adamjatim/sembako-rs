use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{admin_products, published_products};
use crate::http::middleware::require_role;
use crate::models::UserRole;

pub fn routes(route: &mut Router) {
    route
        .prefix("/admin")
        .middleware(Authenticate)
        .middleware(require_role(&[UserRole::Admin, UserRole::Editor]))
        .group(|route| {
            route.redirect("/", "/admin/products");
            route.get("/products", admin_products::index);
            route.get("/products/create", admin_products::create);
            route.post("/products", admin_products::store);
            route.get("/products/{product}/edit", admin_products::edit);
            route.patch("/products/{product}", admin_products::update);
            route.delete("/products/{product}", admin_products::destroy);
            route.post("/products/{product}/publish", published_products::store);
            route.delete("/products/{product}/publish", published_products::destroy);
        });
}
