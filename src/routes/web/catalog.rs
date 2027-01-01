use laravel::prelude::*;

use crate::http::handlers::products;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/katalog");
    route.prefix("/katalog").group(|route| {
        route.get("/", products::index);
        route.get("/{product}", products::show);
    });
}
