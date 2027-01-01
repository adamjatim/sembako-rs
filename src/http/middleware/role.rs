use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{User, UserRole};

#[middleware]
pub async fn require_role(
    auth: Auth<User>,
    request: Request,
    next: Next,
    roles: &'static [UserRole],
) -> laravel::Result<Response> {
    let user = auth.user().await?;

    laravel::abort_unless(user.is_some_and(|user| user.has_role(roles)), 403)?;

    Ok(next.run(request).await)
}
