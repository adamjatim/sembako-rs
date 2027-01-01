use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::dashboard;

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
    });
}
