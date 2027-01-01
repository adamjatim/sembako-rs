use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, register};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", register::create);
        route.post("/register", register::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
    });
}
