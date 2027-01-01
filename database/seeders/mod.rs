pub mod demo_user;
pub mod product_seeder;

pub use demo_user::demo_users;
pub use product_seeder::products;

use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    products().await?;
    demo_users().await?;

    Ok(())
}
