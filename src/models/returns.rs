use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Order, Product, User};

#[model]
pub struct Return {
    pub id: i64,
    pub order_id: i64,
    pub product_id: i64,
    pub quantity: i64,
    pub reason: String,
    pub user_id: Option<i64>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Order>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

#[factory(Return)]
pub struct ReturnFactory;

impl ReturnFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Return> {
        create!(Return {
            order: Order::factory(),
            product: Product::factory(),
            quantity: 1,
            reason: "Kemasan rusak",
            created_at: laravel::now(),
        })
    }
}
