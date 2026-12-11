use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Transaction {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub amount: bigdecimal::BigDecimal,
    pub r#type: String,
    pub payment_method: Option<String>,
    pub description: String,
    pub responsible_user_id: Option<Uuid>,
    pub order_id: Option<i64>,
    pub purchase_id: Option<i64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTransactionRequest {
    pub amount: bigdecimal::BigDecimal,
    pub r#type: String, // INCOME | EXPENSE
    pub payment_method: Option<String>,
    pub description: String,
    pub order_id: Option<i64>,
    pub purchase_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CashierView {
    pub balance: bigdecimal::BigDecimal,
    pub transactions: Vec<Transaction>,
}
