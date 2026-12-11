use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Purchase {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub supplier_id: Option<i64>,
    pub active: bool,
    pub total: Option<bigdecimal::BigDecimal>,
    pub paid_amount: Option<bigdecimal::BigDecimal>,
    pub balance: Option<bigdecimal::BigDecimal>,
    pub payment_method: Option<String>,
    pub payment_status: Option<String>,
    pub description: Option<String>,
    pub nfe: Option<String>,
    pub entry_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub canceled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct ProductPurchase {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub purchase_id: i64,
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price: bigdecimal::BigDecimal,
    pub total: Option<bigdecimal::BigDecimal>,
}

#[derive(Debug, Deserialize)]
pub struct PurchaseItemInput {
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price: bigdecimal::BigDecimal,
}

#[derive(Debug, Deserialize)]
pub struct CreatePurchaseRequest {
    pub supplier_id: Option<i64>,
    pub description: Option<String>,
    pub nfe: Option<String>,
    pub payment_method: Option<String>,
    pub payment_status: Option<String>,
    pub paid_amount: Option<bigdecimal::BigDecimal>,
    pub items: Vec<PurchaseItemInput>,
}

#[derive(Debug, Serialize)]
pub struct PurchaseView {
    #[serde(flatten)]
    pub purchase: Purchase,
    pub items: Vec<ProductPurchase>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePurchaseRequest {
    pub payment_status: Option<String>,
    pub payment_method: Option<String>,
    pub paid_amount: Option<bigdecimal::BigDecimal>,
    pub description: Option<String>,
    pub nfe: Option<String>,
}
