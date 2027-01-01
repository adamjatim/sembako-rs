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
