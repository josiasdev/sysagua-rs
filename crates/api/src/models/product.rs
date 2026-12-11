use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Product {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub name: String,
    pub price: Option<bigdecimal::BigDecimal>,
    pub cost: Option<bigdecimal::BigDecimal>,
    pub unit: String,
    pub brand: Option<String>,
    pub category_id: Option<i64>,
    pub line_id: Option<i64>,
    pub ncm: Option<String>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub price: Option<bigdecimal::BigDecimal>,
    pub cost: Option<bigdecimal::BigDecimal>,
    pub unit: String,
    pub brand: Option<String>,
    pub category_id: Option<i64>,
    pub line_id: Option<i64>,
    pub ncm: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub price: Option<bigdecimal::BigDecimal>,
    pub cost: Option<bigdecimal::BigDecimal>,
    pub unit: Option<String>,
    pub brand: Option<String>,
    pub category_id: Option<i64>,
    pub line_id: Option<i64>,
    pub ncm: Option<String>,
    pub active: Option<bool>,
}
