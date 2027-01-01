use laravel::db::seeder;
use laravel::model::row;

use crate::models::{User, UserRole};

#[seeder]
pub async fn demo_users() -> laravel::Result<()> {
    let users = [
        ("Admin Toko", "admin@tokogrosir.test", UserRole::Admin),
        ("Editor Produk", "editor@tokogrosir.test", UserRole::Editor),
        ("Member Contoh", "member@tokogrosir.test", UserRole::Member),
        ("Kasir Contoh", "kasir@tokogrosir.test", UserRole::Kasir),
        ("Petugas Gudang", "gudang@tokogrosir.test", UserRole::Gudang),
        ("Penata Barang", "etalase@tokogrosir.test", UserRole::PenataBarang),
        ("Kurir Contoh", "kurir@tokogrosir.test", UserRole::Kurir),
        ("Manajer Contoh", "manajer@tokogrosir.test", UserRole::Manajer),
    ]
    .map(|(name, email, role)| {
        row!(User {
            name,
            email,
            email_verified_at: laravel::now(),
            password: "password",
            role,
        })
    });

    User::upsert(users, [User::email], (User::name, User::role)).await?;

    Ok(())
}
