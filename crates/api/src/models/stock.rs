use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Stock {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub product_id: i64,
    pub initial_quantity: i32,
    pub total_entries: i32,
    pub total_withdrawals: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct StockView {
    #[serde(flatten)]
    pub stock: Stock,
    pub current_quantity: i32,
}

impl From<Stock> for StockView {
    fn from(s: Stock) -> Self {
        let current_quantity = s.initial_quantity + s.total_entries - s.total_withdrawals;
        Self {
            stock: s,
            current_quantity,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateStockRequest {
    pub product_id: i64,
    pub initial_quantity: i32,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct StockHistory {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub stock_id: i64,
    pub responsible_user_id: Option<uuid::Uuid>,
    pub r#type: String,
    pub quantity: i32,
    pub description: Option<String>,
    pub date: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateStockMovementRequest {
    pub stock_id: i64,
    pub r#type: String, // ENTRY | WITHDRAWAL
    pub quantity: i32,
    pub description: Option<String>,
}
