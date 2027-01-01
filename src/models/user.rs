use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Order;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Editor,
    Member,
    Kasir,
    Gudang,
    PenataBarang,
    Kurir,
    Manajer,
}

impl UserRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::Editor => "Editor Produk",
            Self::Member => "Member",
            Self::Kasir => "Kasir",
            Self::Gudang => "Petugas Gudang",
            Self::PenataBarang => "Penata Barang",
            Self::Kurir => "Kurir",
            Self::Manajer => "Manajer",
        }
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: UserRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
    #[has_many(foreign_key = "courier_id")]
    pub deliveries: HasMany<Order>,
}

impl User {
    pub fn has_role(&self, roles: &[UserRole]) -> bool {
        roles.contains(&self.role)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: UserRole::Member,
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn with_role(self, role: UserRole) -> Self {
        self.state(move |user, _| user.role(role))
    }

    pub fn admin(self) -> Self {
        self.with_role(UserRole::Admin)
    }

    pub fn editor(self) -> Self {
        self.with_role(UserRole::Editor)
    }

    pub fn member(self) -> Self {
        self.with_role(UserRole::Member)
    }

    pub fn kasir(self) -> Self {
        self.with_role(UserRole::Kasir)
    }

    pub fn gudang(self) -> Self {
        self.with_role(UserRole::Gudang)
    }

    pub fn penata_barang(self) -> Self {
        self.with_role(UserRole::PenataBarang)
    }

    pub fn kurir(self) -> Self {
        self.with_role(UserRole::Kurir)
    }

    pub fn manajer(self) -> Self {
        self.with_role(UserRole::Manajer)
    }
}
