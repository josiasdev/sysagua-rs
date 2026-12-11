use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Customer {
    pub id: i64,
    pub company_id: Option<Uuid>,
    pub name: String,
    pub phone: Option<String>,
    pub cnpj: Option<String>,
    pub active: bool,
    pub street: Option<String>,
    pub number: Option<String>,
    pub neighborhood: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub created_at: NaiveDate,
}

#[derive(Debug, Deserialize, Default)]
pub struct AddressInput {
    pub street: Option<String>,
    pub number: Option<String>,
    pub neighborhood: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCustomerRequest {
    pub name: String,
    pub phone: Option<String>,
    pub cnpj: Option<String>,
    pub address: Option<AddressInput>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCustomerRequest {
    pub name: Option<String>,
    pub phone: Option<String>,
    pub cnpj: Option<String>,
    pub active: Option<bool>,
    pub address: Option<AddressInput>,
}
