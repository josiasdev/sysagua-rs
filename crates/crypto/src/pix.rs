use async_trait::async_trait;
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::CryptoError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PixCharge {
    pub id: String,
    pub amount_brl: BigDecimal,
    pub status: String,
    pub copy_paste_code: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PixConfirmation {
    pub id: String,
    pub confirmed: bool,
    pub status: String,
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[async_trait]
pub trait PixProvider: Send + Sync {
    async fn create_charge(
        &self,
        amount_brl: BigDecimal,
        description: &str,
    ) -> Result<PixCharge, CryptoError>;

    async fn confirm_payment(&self, charge_id: &str) -> Result<PixConfirmation, CryptoError>;
}

#[derive(Clone, Default)]
pub struct MockPixProvider;

#[async_trait]
impl PixProvider for MockPixProvider {
    async fn create_charge(
        &self,
        amount_brl: BigDecimal,
        description: &str,
    ) -> Result<PixCharge, CryptoError> {
        if amount_brl <= 0i64 {
            return Err(CryptoError::Config("amount_brl must be > 0".into()));
        }
        let id = Uuid::new_v4().to_string();
        let code = format!(
            "00020126BR.GOV.BCB.PIX0114+55999999999052040000530398654{}5802BR5911SYSAGUA6009SAOPAULO62070503***6304ABCD",
            amount_brl
        );
        Ok(PixCharge {
            id,
            amount_brl,
            status: "pending".into(),
            copy_paste_code: code,
            description: description.to_string(),
            created_at: Utc::now(),
        })
    }

    async fn confirm_payment(&self, charge_id: &str) -> Result<PixConfirmation, CryptoError> {
        if charge_id.trim().is_empty() {
            return Err(CryptoError::Config("charge_id is required".into()));
        }
        Ok(PixConfirmation {
            id: charge_id.to_string(),
            confirmed: true,
            status: "confirmed".into(),
            confirmed_at: Some(Utc::now()),
        })
    }
}

pub fn pix_provider_from_env() -> Result<Box<dyn PixProvider>, CryptoError> {
    let provider = std::env::var("PIX_PROVIDER").unwrap_or_else(|_| "mock".into());
    match provider.to_lowercase().as_str() {
        "mock" | "" => Ok(Box::new(MockPixProvider)),
        other => Err(CryptoError::Config(format!(
            "unsupported PIX_PROVIDER: {other}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[tokio::test]
    async fn mock_pix_charge_and_confirm() {
        let provider = MockPixProvider;
        let charge = provider
            .create_charge(BigDecimal::from_str("25.00").unwrap(), "teste")
            .await
            .unwrap();
        assert_eq!(charge.status, "pending");
        assert!(charge.copy_paste_code.contains("PIX"));
        let ok = provider.confirm_payment(&charge.id).await.unwrap();
        assert!(ok.confirmed);
    }
}
