use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{OrderItem, Return, User, UserRole};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderType {
    Pos,
    Online,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Completed,
    Pending,
    Shipping,
    Delivered,
    Cancelled,
}

#[model]
pub struct Order {
    pub id: i64,
    pub user_id: i64,
    pub order_type: OrderType,
    pub order_number: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub courier_id: Option<i64>,
    pub shipping_at: Option<Timestamp>,
    pub delivered_at: Option<Timestamp>,
    pub status: OrderStatus,
    pub total: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub cancelled_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to(foreign_key = "courier_id")]
    pub courier: BelongsTo<Option<User>>,
    #[has_many]
    pub items: HasMany<OrderItem>,
    #[has_many]
    pub returns: HasMany<Return>,
}

impl Order {
    pub fn display_number(&self) -> String {
        self.order_number
            .clone()
            .unwrap_or_else(|| format!("#{}", self.id))
    }

    pub fn is_online(&self) -> bool {
        self.order_type == OrderType::Online
    }

    pub fn is_pos(&self) -> bool {
        self.order_type == OrderType::Pos
    }
}

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view(user: &User, order: &Order) -> Access {
        let allowed = match user.role {
            UserRole::Admin | UserRole::Kasir | UserRole::Manajer => true,
            UserRole::Member => order.user_id == user.id,
            UserRole::Kurir => order.courier_id == Some(user.id),
            _ => false,
        };

        if allowed {
            Access::allow()
        } else {
            Access::deny("Anda tidak memiliki akses ke pesanan ini.")
        }
    }

    pub fn view_receipt(user: &User, order: &Order) -> bool {
        order.is_pos() && user.has_role(&[UserRole::Admin, UserRole::Kasir])
    }

    pub fn assign_courier(user: &User, _order: &Order) -> bool {
        user.role == UserRole::Admin
    }

    pub fn mark_shipping(user: &User, order: &Order) -> bool {
        user.role == UserRole::Admin
            || (user.role == UserRole::Kurir && order.courier_id == Some(user.id))
    }

    pub fn mark_delivered(user: &User, order: &Order) -> bool {
        user.role == UserRole::Admin
            || (user.role == UserRole::Kurir && order.courier_id == Some(user.id))
    }

    pub fn cancel(user: &User, order: &Order) -> bool {
        user.role == UserRole::Admin
            || (user.role == UserRole::Member && order.user_id == user.id)
    }

    pub fn record_return(user: &User, _order: &Order) -> bool {
        user.has_role(&[UserRole::Admin, UserRole::Kasir])
    }
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            user: crate::models::User::factory(),
            order_type: OrderType::Pos,
            status: OrderStatus::Completed,
            total: 25_000,
        })
    }

    pub fn online(self) -> Self {
        self.state(|order, _| {
            order
                .order_type(OrderType::Online)
                .status(OrderStatus::Pending)
                .address(Some("Jl. Merdeka No. 10, Jakarta"))
                .phone(Some("081234567890"))
        })
    }

    pub fn shipping(self, courier: &User) -> Self {
        let courier_id = courier.id;
        self.state(move |order, _| {
            order
                .order_type(OrderType::Online)
                .status(OrderStatus::Shipping)
                .courier_id(Some(courier_id))
                .shipping_at(Some(laravel::now()))
        })
    }

    pub fn delivered(self, courier: &User) -> Self {
        let courier_id = courier.id;
        self.state(move |order, _| {
            order
                .order_type(OrderType::Online)
                .status(OrderStatus::Delivered)
                .courier_id(Some(courier_id))
                .shipping_at(Some(laravel::now()))
                .delivered_at(Some(laravel::now()))
        })
    }

    pub fn cancelled(self, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        self.state(move |order, _| {
            order
                .order_type(OrderType::Online)
                .status(OrderStatus::Cancelled)
                .cancelled_at(Some(laravel::now()))
                .cancel_reason(Some(&reason))
        })
    }
}
