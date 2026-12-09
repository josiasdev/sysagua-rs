pub mod error;
pub mod pix;
pub mod pricing;
pub mod solana;
pub mod stellar;

use async_trait::async_trait;
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use error::CryptoError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    Stellar,
    Solana,
}

impl Network {
    pub fn as_str(&self) -> &'static str {
        match self {
            Network::Stellar => "stellar",
            Network::Solana => "solana",
        }
    }
}

impl std::str::FromStr for Network {
    type Err = CryptoError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "stellar" => Ok(Network::Stellar),
            "solana" => Ok(Network::Solana),
            _ => Err(CryptoError::Config(format!("unsupported network: {s}"))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentIntent {
    pub id: Uuid,
    pub network: Network,
    pub asset: String,
    pub amount: BigDecimal,
    pub destination_address: String,
    pub reference: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settlement {
    pub intent_id: Uuid,
    pub network: Network,
    pub tx_hash: String,
    pub confirmed: bool,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub raw_status: String,
}

#[async_trait]
pub trait CryptoPaymentProvider: Send + Sync {
    fn network(&self) -> Network;
    fn wallet_address(&self) -> &str;

    async fn create_intent(
        &self,
        amount: BigDecimal,
        asset: &str,
        reference: &str,
    ) -> Result<PaymentIntent, CryptoError>;

    async fn verify_settlement(
        &self,
        intent: &PaymentIntent,
        tx_hash: &str,
    ) -> Result<Settlement, CryptoError>;
}
