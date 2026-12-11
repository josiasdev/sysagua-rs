use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Plan {
    pub id: i32,
    pub code: String,
    pub name: String,
    pub price_cents: i32,
    pub interval_months: i32,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Subscription {
    pub id: Uuid,
    pub company_id: Uuid,
    pub plan_id: i32,
    pub status: String,
    pub trial_ends_at: Option<DateTime<Utc>>,
    pub current_period_end: Option<DateTime<Utc>>,
    pub provider: Option<String>,
    pub provider_subscription_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct BillingPayment {
    pub id: Uuid,
    pub subscription_id: Uuid,
    pub company_id: Uuid,
    pub method: String,
    pub amount_cents: i32,
    pub status: String,
    pub provider_charge_id: Option<String>,
    pub checkout_url: Option<String>,
    pub paid_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CheckoutRequest {
    pub plan_code: String,
    pub method: String, // PIX | CREDIT_CARD | DEBIT_CARD | BOLETO
}

#[derive(Debug, Serialize)]
pub struct CheckoutResponse {
    pub payment_id: Uuid,
    pub checkout_url: String,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct WebhookRequest {
    pub provider_charge_id: String,
    pub status: String,
}
