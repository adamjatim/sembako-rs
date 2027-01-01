use laravel::prelude::*;

use crate::actions::orders;
use crate::models::{Order, OrderPolicy};

#[laravel::input]
#[validate(authorize(OrderPolicy::assign_courier, route))]
pub struct AssignCourierInput {
    #[validate(required, min_value(1))]
    pub courier_id: i64,
}

pub async fn store(
    order: Order,
    Valid(input): Valid<AssignCourierInput>,
) -> laravel::Result<Redirect> {
    orders::assign_courier(order.id, input.courier_id).await?;

    Ok(Redirect::back().with("status", "Kurir berhasil ditugaskan untuk pesanan ini."))
}
