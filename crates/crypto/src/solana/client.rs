use bigdecimal::BigDecimal;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CryptoPaymentProvider, Network, PaymentIntent, Settlement, error::CryptoError};

#[derive(Clone)]
pub struct SolanaProvider {
    http: reqwest::Client,
    rpc_url: String,
    treasury_address: String,
    network_name: String,
}

#[derive(Serialize)]
struct RpcRequest<'a, T> {
    jsonrpc: &'a str,
    id: u8,
    method: &'a str,
    params: T,
}

#[derive(Debug, Deserialize)]
struct RpcResponse<T> {
    result: Option<T>,
}

#[derive(Debug, Deserialize)]
struct SignatureStatusesResult {
    value: Vec<Option<SignatureStatus>>,
}

#[derive(Debug, Deserialize)]
struct SignatureStatus {
    #[serde(default)]
    err: Option<serde_json::Value>,
    #[serde(default, rename = "confirmationStatus")]
    confirmation_status: Option<String>,
}

impl SolanaProvider {
    pub fn new(
        rpc_url: String,
        treasury_address: String,
        network_name: String,
    ) -> Result<Self, CryptoError> {
        if rpc_url.trim().is_empty() {
            return Err(CryptoError::Config("SOLANA_RPC_URL is required".into()));
        }
        if treasury_address.trim().is_empty() {
            return Err(CryptoError::Config(
                "SOLANA_TREASURY_ADDRESS is required".into(),
            ));
        }
        Ok(Self {
            http: reqwest::Client::new(),
            rpc_url,
            treasury_address,
            network_name,
        })
    }

    pub fn from_env() -> Result<Self, CryptoError> {
        let rpc = std::env::var("SOLANA_RPC_URL")
            .unwrap_or_else(|_| "https://api.devnet.solana.com".into());
        let treasury = std::env::var("SOLANA_TREASURY_ADDRESS").unwrap_or_default();
        let network = std::env::var("SOLANA_NETWORK").unwrap_or_else(|_| "devnet".into());
        Self::new(rpc, treasury, network)
    }

    pub fn network_name(&self) -> &str {
        &self.network_name
    }
}

#[async_trait::async_trait]
impl CryptoPaymentProvider for SolanaProvider {
    fn network(&self) -> Network {
        Network::Solana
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
            network: Network::Solana,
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
        let body = RpcRequest {
            jsonrpc: "2.0",
            id: 1,
            method: "getSignatureStatuses",
            params: (
                vec![tx_hash],
                serde_json::json!({"searchTransactionHistory": true}),
            ),
        };
        let res = self
            .http
            .post(&self.rpc_url)
            .json(&body)
            .send()
            .await
            .map_err(|e| CryptoError::Network(e.to_string()))?;
        if !res.status().is_success() {
            return Err(CryptoError::Network(format!(
                "solana rpc status {}",
                res.status()
            )));
        }
        let rpc: RpcResponse<SignatureStatusesResult> = res
            .json()
            .await
            .map_err(|e| CryptoError::InvalidResponse(e.to_string()))?;
        let status = rpc
            .result
            .and_then(|r| r.value.into_iter().next().flatten())
            .ok_or_else(|| CryptoError::NotFound("signature not found".into()))?;

        let confirmed = status.err.is_none()
            && matches!(
                status.confirmation_status.as_deref(),
                Some("confirmed") | Some("finalized")
            );

        Ok(Settlement {
            intent_id: intent.id,
            network: Network::Solana,
            tx_hash: tx_hash.to_string(),
            confirmed,
            confirmed_at: if confirmed { Some(Utc::now()) } else { None },
            raw_status: status
                .confirmation_status
                .unwrap_or_else(|| "unknown".into()),
        })
    }
}
