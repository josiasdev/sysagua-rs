use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Supplier {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub social_reason: String,
    pub trade_name: Option<String>,
    pub cnpj: Option<String>,
    pub phone: Option<String>,
    pub state_registration: Option<String>,
    pub municipal_registration: Option<String>,
    pub active: bool,
    pub street: Option<String>,
    pub number: Option<String>,
    pub neighborhood: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSupplierRequest {
    pub social_reason: String,
    pub trade_name: Option<String>,
    pub cnpj: Option<String>,
    pub phone: Option<String>,
    pub state_registration: Option<String>,
    pub municipal_registration: Option<String>,
    pub address: Option<crate::models::customer::AddressInput>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSupplierRequest {
    pub social_reason: Option<String>,
    pub trade_name: Option<String>,
    pub cnpj: Option<String>,
    pub phone: Option<String>,
    pub state_registration: Option<String>,
    pub municipal_registration: Option<String>,
    pub active: Option<bool>,
    pub address: Option<crate::models::customer::AddressInput>,
}
