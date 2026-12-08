use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PaymentIntentRow {
    pub id: Uuid,
    pub order_id: Option<i64>,
    pub network: String,
    pub asset: String,
    pub amount: BigDecimal,
    pub destination_address: String,
    pub reference: String,
    pub status: String,
    pub tx_hash: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct SettlementRow {
    pub id: i64,
    pub intent_id: Uuid,
    pub network: String,
    pub tx_hash: String,
    pub confirmed: bool,
    pub raw_status: Option<String>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePaymentIntentRequest {
    pub order_id: Option<i64>,
    pub network: String, // stellar | solana
    pub asset: String,   // XLM, USDC, SOL, ...
    pub amount: BigDecimal,
    pub reference: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ConfirmSettlementRequest {
    pub tx_hash: String,
}
