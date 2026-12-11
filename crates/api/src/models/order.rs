use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Order {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub customer_id: Option<i64>,
    pub delivery_person_id: Option<i64>,
    pub delivery_status: String,
    pub total: Option<bigdecimal::BigDecimal>,
    pub paid_amount: Option<bigdecimal::BigDecimal>,
    pub balance: Option<bigdecimal::BigDecimal>,
    pub payment_method: Option<String>,
    pub payment_status: Option<String>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub canceled_at: Option<DateTime<Utc>>,
    pub stock_processed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ProductOrder {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub order_id: i64,
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price: bigdecimal::BigDecimal,
    pub total: Option<bigdecimal::BigDecimal>,
}

#[derive(Debug, Deserialize)]
pub struct OrderItemInput {
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price: bigdecimal::BigDecimal,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub customer_id: Option<i64>,
    pub delivery_person_id: Option<i64>,
    pub description: Option<String>,
    pub payment_method: Option<String>,
    pub payment_status: Option<String>,
    pub paid_amount: Option<bigdecimal::BigDecimal>,
    pub items: Vec<OrderItemInput>,
}

#[derive(Debug, Serialize)]
pub struct OrderView {
    #[serde(flatten)]
    pub order: Order,
    pub items: Vec<ProductOrder>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrderRequest {
    pub delivery_status: Option<String>,
    pub payment_status: Option<String>,
    pub payment_method: Option<String>,
    pub paid_amount: Option<bigdecimal::BigDecimal>,
    pub description: Option<String>,
}
