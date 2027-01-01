use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{OrderItem, Return, StockMovement, User, UserRole};

#[model]
pub struct Product {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category: Option<String>,
    pub price: i64,
    #[default]
    pub member_discount: i64,
    #[default]
    pub stock_gudang: i64,
    #[default]
    pub stock_etalase: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub order_items: HasMany<OrderItem>,
    #[has_many]
    pub stock_movements: HasMany<StockMovement>,
    #[has_many]
    pub returns: HasMany<Return>,
}

impl Product {
    pub fn is_published(&self) -> bool {
        self.published_at.is_some()
    }

    pub fn member_price(&self) -> i64 {
        (self.price - self.member_discount).max(0)
    }

    pub fn price_for(&self, user: Option<&User>) -> i64 {
        if user.is_some_and(|u| u.role == UserRole::Member) {
            self.member_price()
        } else {
            self.price
        }
    }
}

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(user: &User) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Editor])
    }

    pub fn create(user: &User) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Editor])
    }

    pub fn update(user: &User, _product: &Product) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Editor])
    }

    pub fn delete(user: &User, _product: &Product) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Editor])
    }

    pub fn publish(user: &User, _product: &Product) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Editor])
    }

    pub fn receive_stock(user: &User) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Gudang])
    }

    pub fn move_to_etalase(user: &User) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Gudang])
    }

    pub fn adjust_etalase(user: &User) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::PenataBarang])
    }

    pub fn view_stock_history(user: &User) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Gudang, UserRole::PenataBarang])
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            sku: format!("SKU-{}", fake.unique().number::<u32>(100_000..=999_999)),
            name: fake.words(2),
            category: Some("Sembako"),
            price: 25_000,
            member_discount: 2_000,
            stock_gudang: 20,
            stock_etalase: 10,
            published_at: Some(laravel::now()),
        })
    }

    pub fn published(self) -> Self {
        self.state(|product, _| product.published_at(Some(laravel::now())))
    }

    pub fn draft(self) -> Self {
        self.state(|product, _| product.published_at(None::<Timestamp>))
    }

    pub fn with_gudang(self, quantity: i64) -> Self {
        self.state(move |product, _| product.stock_gudang(quantity))
    }

    pub fn with_etalase(self, quantity: i64) -> Self {
        self.state(move |product, _| product.stock_etalase(quantity))
    }

    pub fn with_member_discount(self, discount: i64) -> Self {
        self.state(move |product, _| product.member_discount(discount))
    }
}
