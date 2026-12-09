use axum::{
    Json,
    extract::{Path, State},
};
use std::str::FromStr;
use sysagua_crypto::{
    CryptoPaymentProvider, Network, solana::SolanaProvider, stellar::StellarProvider,
};
use uuid::Uuid;

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::payment::{
        ConfirmSettlementRequest, CreatePaymentIntentRequest, PaymentIntentRow, SettlementRow,
    },
    state::AppState,
};

fn provider_for(network: &Network) -> ApiResult<Box<dyn CryptoPaymentProvider>> {
    match network {
        Network::Stellar => {
            let p = StellarProvider::from_env().map_err(|e| ApiError::BadRequest(e.to_string()))?;
            Ok(Box::new(p))
        }
        Network::Solana => {
            let p = SolanaProvider::from_env().map_err(|e| ApiError::BadRequest(e.to_string()))?;
            Ok(Box::new(p))
        }
    }
}

pub async fn create_intent(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(p): Json<CreatePaymentIntentRequest>,
) -> ApiResult<Json<PaymentIntentRow>> {
    let network = Network::from_str(&p.network).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    if p.amount <= 0i64 {
        return Err(ApiError::BadRequest("amount must be > 0".into()));
    }
    let provider = provider_for(&network)?;
    let reference = p
        .reference
        .unwrap_or_else(|| format!("sysagua-{}", Uuid::new_v4()));
    let intent = provider
        .create_intent(p.amount.clone(), &p.asset, &reference)
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let row = sqlx::query_as::<_, PaymentIntentRow>(
        r#"INSERT INTO payment_intents (id, order_id, network, asset, amount, destination_address, reference, status)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
           RETURNING id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at"#
    )
    .bind(intent.id)
    .bind(p.order_id)
    .bind(intent.network.as_str())
    .bind(&intent.asset)
    .bind(&intent.amount)
    .bind(&intent.destination_address)
    .bind(&intent.reference)
    .bind(&intent.status)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(row))
}

pub async fn list_intents(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<Vec<PaymentIntentRow>>> {
    let rows = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at FROM payment_intents ORDER BY created_at DESC"
    ).fetch_all(&state.pool).await?;
    Ok(Json(rows))
}

pub async fn get_intent(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PaymentIntentRow>> {
    let row = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at FROM payment_intents WHERE id = $1"
    ).bind(id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    Ok(Json(row))
}

pub async fn confirm_intent(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(p): Json<ConfirmSettlementRequest>,
) -> ApiResult<Json<SettlementRow>> {
    if p.tx_hash.trim().is_empty() {
        return Err(ApiError::BadRequest("tx_hash is required".into()));
    }
    let intent = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at FROM payment_intents WHERE id = $1"
    ).bind(id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;

    let network =
        Network::from_str(&intent.network).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let provider = provider_for(&network)?;
    let provider_intent = sysagua_crypto::PaymentIntent {
        id: intent.id,
        network: network.clone(),
        asset: intent.asset.clone(),
        amount: intent.amount.clone(),
        destination_address: intent.destination_address.clone(),
        reference: intent.reference.clone(),
        status: intent.status.clone(),
        created_at: intent.created_at,
    };
    let settlement = provider
        .verify_settlement(&provider_intent, &p.tx_hash)
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let mut tx = state.pool.begin().await?;
    let row = sqlx::query_as::<_, SettlementRow>(
        r#"INSERT INTO onchain_settlements (intent_id, network, tx_hash, confirmed, raw_status, confirmed_at)
           VALUES ($1,$2,$3,$4,$5,$6)
           RETURNING id, intent_id, network, tx_hash, confirmed, raw_status, confirmed_at, created_at"#
    )
    .bind(intent.id)
    .bind(network.as_str())
    .bind(&settlement.tx_hash)
    .bind(settlement.confirmed)
    .bind(&settlement.raw_status)
    .bind(settlement.confirmed_at)
    .fetch_one(&mut *tx)
    .await?;

    let new_status = if settlement.confirmed {
        "confirmed"
    } else {
        "failed"
    };
    sqlx::query(
        "UPDATE payment_intents SET status = $1, tx_hash = $2, updated_at = now() WHERE id = $3",
    )
    .bind(new_status)
    .bind(&settlement.tx_hash)
    .bind(intent.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(row))
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use sysagua_crypto::Network;

    #[test]
    fn payments_network_parse() {
        assert_eq!(Network::from_str("stellar").unwrap().as_str(), "stellar");
        assert_eq!(Network::from_str("solana").unwrap().as_str(), "solana");
        assert!(Network::from_str("bitcoin").is_err());
    }
}
