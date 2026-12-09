use bigdecimal::BigDecimal;
use serde::Deserialize;

use crate::error::CryptoError;

#[derive(Clone)]
pub struct PriceClient {
    http: reqwest::Client,
    base_url: String,
    api_key: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PriceResponse {
    pub asset: String,
    pub currency: String,
    pub price: BigDecimal,
}

impl PriceClient {
    pub fn new(base_url: String, api_key: Option<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url,
            api_key,
        }
    }

    pub fn from_env() -> Result<Self, CryptoError> {
        let base_url = std::env::var("PRICE_API_URL")
            .map_err(|_| CryptoError::Config("PRICE_API_URL is required".into()))?;
        if base_url.trim().is_empty() {
            return Err(CryptoError::Config("PRICE_API_URL is required".into()));
        }
        let api_key = std::env::var("PRICE_API_KEY")
            .ok()
            .filter(|value| !value.trim().is_empty());
        Ok(Self::new(base_url, api_key))
    }

    /// Fetches price as 1 `asset` = `price` `currency` from `{base_url}/price?asset=...&currency=...`.
    /// External provider is env-configured; this keeps the adapter generic.
    pub async fn quote(&self, asset: &str, currency: &str) -> Result<BigDecimal, CryptoError> {
        let mut req = self
            .http
            .get(format!("{}/price", self.base_url.trim_end_matches('/')))
            .query(&[("asset", asset), ("currency", currency)]);
        if let Some(key) = &self.api_key {
            req = req.bearer_auth(key);
        }
        let res = req
            .send()
            .await
            .map_err(|e| CryptoError::Network(e.to_string()))?;
        if !res.status().is_success() {
            return Err(CryptoError::Network(format!(
                "price api status {}",
                res.status()
            )));
        }
        let body: PriceResponse = res
            .json()
            .await
            .map_err(|e| CryptoError::InvalidResponse(e.to_string()))?;
        if body.asset.is_empty() || body.currency.is_empty() {
            return Err(CryptoError::InvalidResponse(
                "missing asset/currency".into(),
            ));
        }
        Ok(body.price)
    }
}
