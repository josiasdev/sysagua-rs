use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PaymentIntentRow {
    pub id: Uuid,
    pub company_id: Option<Uuid>,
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
    pub company_id: Option<Uuid>,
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

#[derive(Debug, Deserialize)]
pub struct PriceQuoteQuery {
    pub asset: String,
    pub currency: Option<String>,
    pub amount_brl: Option<BigDecimal>,
    pub amount_asset: Option<BigDecimal>,
}

#[derive(Debug, Serialize)]
pub struct PriceQuoteResponse {
    pub asset: String,
    pub currency: String,
    pub price: BigDecimal,
    pub amount_brl: Option<BigDecimal>,
    pub amount_asset: Option<BigDecimal>,
    pub label_pt: String,
}

#[derive(Debug, Deserialize)]
pub struct CreatePixChargeRequest {
    pub amount_brl: BigDecimal,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PixChargeResponse {
    pub id: String,
    pub amount_brl: BigDecimal,
    pub status: String,
    pub status_label_pt: String,
    pub copy_paste_code: String,
    pub description: String,
    pub steps_pt: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ConfirmPixRequest {
    pub charge_id: String,
}

#[derive(Debug, Serialize)]
pub struct PixConfirmResponse {
    pub id: String,
    pub confirmed: bool,
    pub status: String,
    pub status_label_pt: String,
}

#[derive(Debug, Default, Serialize)]
pub struct ReconcileSummary {
    pub checked: u32,
    pub confirmed: u32,
    pub failed: u32,
    pub skipped: u32,
}
