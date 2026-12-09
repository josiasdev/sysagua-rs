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

pub fn brl_to_asset(
    amount_brl: &BigDecimal,
    price_brl_per_asset: &BigDecimal,
) -> Result<BigDecimal, CryptoError> {
    if price_brl_per_asset <= &BigDecimal::from(0) {
        return Err(CryptoError::Config("price must be > 0".into()));
    }
    if amount_brl < &BigDecimal::from(0) {
        return Err(CryptoError::Config("amount_brl must be >= 0".into()));
    }
    Ok((amount_brl / price_brl_per_asset).with_scale_round(7, bigdecimal::RoundingMode::HalfUp))
}

pub fn asset_to_brl(
    amount_asset: &BigDecimal,
    price_brl_per_asset: &BigDecimal,
) -> Result<BigDecimal, CryptoError> {
    if price_brl_per_asset <= &BigDecimal::from(0) {
        return Err(CryptoError::Config("price must be > 0".into()));
    }
    if amount_asset < &BigDecimal::from(0) {
        return Err(CryptoError::Config("amount_asset must be >= 0".into()));
    }
    Ok((amount_asset * price_brl_per_asset).with_scale_round(2, bigdecimal::RoundingMode::HalfUp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn converts_brl_to_asset() {
        let brl = BigDecimal::from_str("10.00").unwrap();
        let price = BigDecimal::from_str("2.50").unwrap();
        let asset = brl_to_asset(&brl, &price).unwrap();
        assert_eq!(asset, BigDecimal::from_str("4.0000000").unwrap());
    }

    #[test]
    fn converts_asset_to_brl() {
        let asset = BigDecimal::from_str("4.0000000").unwrap();
        let price = BigDecimal::from_str("2.50").unwrap();
        let brl = asset_to_brl(&asset, &price).unwrap();
        assert_eq!(brl, BigDecimal::from_str("10.00").unwrap());
    }
}
