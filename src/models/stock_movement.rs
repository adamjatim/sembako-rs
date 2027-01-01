use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Product, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MovementType {
    In,
    Move,
    Sale,
    Adjustment,
    Cancel,
    Return,
}

#[model]
pub struct StockMovement {
    pub id: i64,
    pub product_id: i64,
    pub r#type: MovementType,
    pub quantity: i64,
    pub from_location: Option<String>,
    pub to_location: Option<String>,
    pub note: Option<String>,
    pub user_id: Option<i64>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

#[factory(StockMovement)]
pub struct StockMovementFactory;

impl StockMovementFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<StockMovement> {
        create!(StockMovement {
            product: Product::factory(),
            r#type: MovementType::In,
            quantity: 10,
            to_location: Some("gudang"),
            created_at: laravel::now(),
        })
    }
}
