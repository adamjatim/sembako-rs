use app::models::{User, UserRole};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_register_and_become_members(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Budi Santoso"),
            ("email", "Budi@TokoGrosir.test"),
            ("password", "rahasia123"),
            ("password_confirmation", "rahasia123"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("budi@tokogrosir.test"))
        .await?
        .expect("registered user should exist");
    assert_eq!(user.role, UserRole::Member);

    Ok(())
}

#[laravel::test]
async fn users_can_login_and_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().member().create().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    login.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/katalog")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn invalid_login_fails_validation(app: Application) -> laravel::Result<()> {
    let user = User::factory().member().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "salah-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login_and_authenticated_users_to_dashboard(
    app: Application,
) -> laravel::Result<()> {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/pesanan").await.assert_redirect_to("/login");

    let member = User::factory().member().create().await?;
    app.get("/login")
        .acting_as(&member)
        .await
        .assert_redirect_to("/dashboard");
    app.get("/register")
        .acting_as(&member)
        .await
        .assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_view_is("dashboard.index")
        .assert_see(&member.name);

    Ok(())
}
