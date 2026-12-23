use std::default;

use laravel::{
    model::{BelongsTo, HasMany, model},
    numeric::Decimal,
    time::Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::models::Customer;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    #[color(Warning)]
    #[icon(Clock)]
    Pending,
    #[color(Info)]
    #[icon(Package)]
    Processing,
    #[color(Primary)]
    #[icon(Truck)]
    Shipped,
    #[color(Success)]
    #[icon(PackageCheck)]
    Delivered,
    #[color(Danger)]
    #[icon(CircleX)]
    Cancelled,
}

impl OrderStatus {
    pub fn is_open(self) -> bool {
        matches!(self, OrderStatus::Pending | OrderStatus::Processing)
    }
}

#[model(route_key = "number")]
pub struct Order {
    pub id: i64,
    pub customer_id: i64,
    pub number: string,
    #[default]
    pub status: OrderStatus,
    pub total: Decimal,
    pub shipping_country: String,
    pub notes: Option<String>,
    pub placed_at: Timestamp,
    pub shipped_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[has_many]
    pub items: HasMany<OrderItem>,
}

#[model]
pub struct OrderItem {
    pub id: i64,
}
