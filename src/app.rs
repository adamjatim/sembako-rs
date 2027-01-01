use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_views(|views, _| {
            views.minijinja(|environment| {
                environment.add_filter("idr", format_idr);
            });
        })
}

fn format_idr(amount: i64) -> String {
    let negative = amount < 0;
    let mut digits = amount.unsigned_abs().to_string();

    let mut index = digits.len();
    while index > 3 {
        index -= 3;
        digits.insert(index, '.');
    }

    if negative {
        format!("-Rp{digits}")
    } else {
        format!("Rp{digits}")
    }
}

pub fn create() -> Application {
    configure().create()
}
