use bigdecimal::BigDecimal;
use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;

use crate::{CryptoPaymentProvider, Network, PaymentIntent, Settlement, error::CryptoError};

#[derive(Clone)]
pub struct StellarProvider {
    http: reqwest::Client,
    horizon_url: String,
    treasury_address: String,
    network_name: String,
}

#[derive(Debug, Deserialize)]
struct HorizonTransaction {
    successful: bool,
    hash: String,
    #[serde(default)]
    created_at: Option<String>,
}

impl StellarProvider {
    pub fn new(
        horizon_url: String,
        treasury_address: String,
        network_name: String,
    ) -> Result<Self, CryptoError> {
        if horizon_url.trim().is_empty() {
            return Err(CryptoError::Config(
                "STELLAR_HORIZON_URL is required".into(),
            ));
        }
        if treasury_address.trim().is_empty() {
            return Err(CryptoError::Config(
                "STELLAR_TREASURY_ADDRESS is required".into(),
            ));
        }
        Ok(Self {
            http: reqwest::Client::new(),
            horizon_url,
            treasury_address,
            network_name,
        })
    }

    pub fn from_env() -> Result<Self, CryptoError> {
        let horizon = std::env::var("STELLAR_HORIZON_URL")
            .unwrap_or_else(|_| "https://horizon-testnet.stellar.org".into());
        let treasury = std::env::var("STELLAR_TREASURY_ADDRESS").unwrap_or_default();
        let network = std::env::var("STELLAR_NETWORK").unwrap_or_else(|_| "testnet".into());
        Self::new(horizon, treasury, network)
    }

    pub fn network_name(&self) -> &str {
        &self.network_name
    }
}

#[async_trait::async_trait]
impl CryptoPaymentProvider for StellarProvider {
    fn network(&self) -> Network {
        Network::Stellar
    }

    fn wallet_address(&self) -> &str {
        &self.treasury_address
    }

    async fn create_intent(
        &self,
        amount: BigDecimal,
        asset: &str,
        reference: &str,
    ) -> Result<PaymentIntent, CryptoError> {
        if amount <= 0i64 {
            return Err(CryptoError::Config("amount must be > 0".into()));
        }
        Ok(PaymentIntent {
            id: Uuid::new_v4(),
            network: Network::Stellar,
            asset: asset.to_string(),
            amount,
            destination_address: self.treasury_address.clone(),
            reference: reference.to_string(),
            status: "pending".into(),
            created_at: Utc::now(),
        })
    }

    async fn verify_settlement(
        &self,
        intent: &PaymentIntent,
        tx_hash: &str,
    ) -> Result<Settlement, CryptoError> {
        let url = format!(
            "{}/transactions/{}",
            self.horizon_url.trim_end_matches('/'),
            tx_hash
        );
        let res = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| CryptoError::Network(e.to_string()))?;
        if res.status().as_u16() == 404 {
            return Err(CryptoError::NotFound("transaction not found".into()));
        }
        if !res.status().is_success() {
            return Err(CryptoError::Network(format!(
                "horizon status {}",
                res.status()
            )));
        }
        let tx: HorizonTransaction = res
            .json()
            .await
            .map_err(|e| CryptoError::InvalidResponse(e.to_string()))?;
        let confirmed_at = tx
            .created_at
            .as_deref()
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.with_timezone(&Utc));
        Ok(Settlement {
            intent_id: intent.id,
            network: Network::Stellar,
            tx_hash: tx.hash,
            confirmed: tx.successful,
            confirmed_at,
            raw_status: if tx.successful {
                "confirmed".into()
            } else {
                "failed".into()
            },
        })
    }
}
