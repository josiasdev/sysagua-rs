use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DeliveryPerson {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub name: String,
    pub phone: Option<String>,
    pub active: bool,
    pub created_at: NaiveDate,
}

#[derive(Debug, Deserialize)]
pub struct CreateDeliveryPersonRequest {
    pub name: String,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDeliveryPersonRequest {
    pub name: Option<String>,
    pub phone: Option<String>,
    pub active: Option<bool>,
}
