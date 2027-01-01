use laravel::http::{Next, Request, Response, middleware};

use crate::actions::orders::CartItem;
use crate::models::{User, UserRole};

#[middleware]
pub async fn share_context(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    let current_path = request.path().to_owned();

    let cart_count: i64 = match (user.as_ref().map(|u| u.role), request.session().ok()) {
        (Some(UserRole::Member), Some(session)) => session
            .get::<Vec<CartItem>>("online_cart")
            .unwrap_or_default()
            .iter()
            .map(|item| item.quantity)
            .sum(),
        (Some(UserRole::Kasir | UserRole::Admin), Some(session)) => session
            .get::<Vec<CartItem>>("pos_cart")
            .unwrap_or_default()
            .iter()
            .map(|item| item.quantity)
            .sum(),
        _ => 0,
    };

    laravel::view::share("user", user);
    laravel::view::share("cart_count", cart_count);
    laravel::view::share("current_path", current_path);

    Ok(next.run(request).await)
}
