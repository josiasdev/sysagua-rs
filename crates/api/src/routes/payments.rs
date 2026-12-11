use axum::{
    Json,
    extract::{Path, Query, State},
};
use std::str::FromStr;
use sysagua_crypto::{
    CryptoPaymentProvider, Network, PaymentIntent, Settlement,
    pix::pix_provider_from_env,
    pricing::{self, PriceClient},
    solana::SolanaProvider,
    stellar::StellarProvider,
};
use uuid::Uuid;

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::{ApiError, ApiResult},
    models::payment::{
        ConfirmPixRequest, ConfirmSettlementRequest, CreatePaymentIntentRequest,
        CreatePixChargeRequest, PaymentIntentRow, PixChargeResponse, PixConfirmResponse,
        PriceQuoteQuery, PriceQuoteResponse, ReconcileSummary, SettlementRow,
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

fn provider_intent(intent: &PaymentIntentRow, network: Network) -> PaymentIntent {
    PaymentIntent {
        id: intent.id,
        network,
        asset: intent.asset.clone(),
        amount: intent.amount.clone(),
        destination_address: intent.destination_address.clone(),
        reference: intent.reference.clone(),
        status: intent.status.clone(),
        created_at: intent.created_at,
    }
}

async fn settlement_by_hash(
    state: &AppState,
    network: &Network,
    tx_hash: &str,
) -> ApiResult<Option<SettlementRow>> {
    let row = sqlx::query_as::<_, SettlementRow>(
        "SELECT id, intent_id, network, tx_hash, confirmed, raw_status, confirmed_at, created_at
         FROM onchain_settlements WHERE network = $1 AND tx_hash = $2",
    )
    .bind(network.as_str())
    .bind(tx_hash)
    .fetch_optional(&state.pool)
    .await?;
    Ok(row)
}

pub async fn quote(
    _auth: AuthUser,
    Query(q): Query<PriceQuoteQuery>,
) -> ApiResult<Json<PriceQuoteResponse>> {
    let asset = q.asset.trim().to_uppercase();
    if asset.is_empty() {
        return Err(ApiError::BadRequest("asset is required".into()));
    }
    let currency = q.currency.as_deref().unwrap_or("BRL").trim().to_uppercase();

    let client = PriceClient::from_env().map_err(|e| ApiError::Internal(e.to_string()))?;
    let price = client
        .quote(&asset, &currency)
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let amount_asset = match (&q.amount_brl, &q.amount_asset) {
        (Some(brl), None) => Some(
            pricing::brl_to_asset(brl, &price).map_err(|e| ApiError::BadRequest(e.to_string()))?,
        ),
        _ => q.amount_asset.clone(),
    };
    let amount_brl = match (&q.amount_brl, &q.amount_asset) {
        (None, Some(asset_amount)) => Some(
            pricing::asset_to_brl(asset_amount, &price)
                .map_err(|e| ApiError::BadRequest(e.to_string()))?,
        ),
        _ => q.amount_brl.clone(),
    };

    Ok(Json(PriceQuoteResponse {
        asset,
        currency,
        price,
        amount_brl,
        amount_asset,
        label_pt: "Cotacao aproximada para conversao. O valor final pode variar.".into(),
    }))
}

pub async fn create_pix_charge(
    _auth: AuthUser,
    Json(p): Json<CreatePixChargeRequest>,
) -> ApiResult<Json<PixChargeResponse>> {
    if p.amount_brl <= 0i64 {
        return Err(ApiError::BadRequest("amount_brl must be > 0".into()));
    }
    let provider = pix_provider_from_env().map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let description = p
        .description
        .unwrap_or_else(|| "Pagamento SysAgua".to_string());
    let charge = provider
        .create_charge(p.amount_brl.clone(), &description)
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    Ok(Json(PixChargeResponse {
        id: charge.id,
        amount_brl: charge.amount_brl,
        status: charge.status,
        status_label_pt: "Aguardando pagamento".into(),
        copy_paste_code: charge.copy_paste_code,
        description: charge.description,
        steps_pt: vec![
            "1. Copie o codigo Pix.".into(),
            "2. Pague no app do seu banco.".into(),
            "3. Volte aqui e toque em 'Ja paguei'.".into(),
        ],
    }))
}

pub async fn confirm_pix_charge(
    _auth: AuthUser,
    Json(p): Json<ConfirmPixRequest>,
) -> ApiResult<Json<PixConfirmResponse>> {
    let provider = pix_provider_from_env().map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let confirmation = provider
        .confirm_payment(&p.charge_id)
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;
    Ok(Json(PixConfirmResponse {
        id: confirmation.id,
        confirmed: confirmation.confirmed,
        status: confirmation.status.clone(),
        status_label_pt: if confirmation.confirmed {
            "Pagamento confirmado".into()
        } else {
            "Aguardando confirmacao".into()
        },
    }))
}

pub async fn create_intent(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(p): Json<CreatePaymentIntentRequest>,
) -> ApiResult<Json<PaymentIntentRow>> {
    let company_id = tenant::tenant_id(&auth)?;
    let network = Network::from_str(&p.network).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    if p.amount <= 0i64 {
        return Err(ApiError::BadRequest("amount must be > 0".into()));
    }

    let reference = p
        .reference
        .clone()
        .unwrap_or_else(|| format!("sysagua-{}", Uuid::new_v4()));

    if let Some(existing) = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, company_id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at
         FROM payment_intents WHERE reference = $1 AND company_id = $2",
    )
    .bind(&reference)
    .bind(company_id)
    .fetch_optional(&state.pool)
    .await?
    {
        return Ok(Json(existing));
    }

    let provider = provider_for(&network)?;
    let intent = provider
        .create_intent(p.amount.clone(), &p.asset, &reference)
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let row = sqlx::query_as::<_, PaymentIntentRow>(
        r#"INSERT INTO payment_intents (id, company_id, order_id, network, asset, amount, destination_address, reference, status)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'PENDING')
           ON CONFLICT (reference) DO NOTHING
           RETURNING id, company_id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at"#
    )
    .bind(intent.id)
    .bind(company_id)
    .bind(p.order_id)
    .bind(intent.network.as_str())
    .bind(&intent.asset)
    .bind(&intent.amount)
    .bind(&intent.destination_address)
    .bind(&intent.reference)
    .fetch_optional(&state.pool)
    .await?;

    if let Some(row) = row {
        return Ok(Json(row));
    }

    let existing = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, company_id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at
         FROM payment_intents WHERE reference = $1 AND company_id = $2",
    )
    .bind(&intent.reference)
    .bind(company_id)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(existing))
}

pub async fn list_intents(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<Vec<PaymentIntentRow>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let rows = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, company_id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at FROM payment_intents WHERE company_id = $1 ORDER BY created_at DESC"
    ).bind(company_id).fetch_all(&state.pool).await?;
    Ok(Json(rows))
}

pub async fn get_intent(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PaymentIntentRow>> {
    let company_id = tenant::tenant_id(&auth)?;
    let row = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, company_id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at FROM payment_intents WHERE id = $1 AND company_id = $2"
    ).bind(id).bind(company_id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    Ok(Json(row))
}

pub async fn confirm_intent(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(p): Json<ConfirmSettlementRequest>,
) -> ApiResult<Json<SettlementRow>> {
    let company_id = tenant::tenant_id(&auth)?;
    let tx_hash = p.tx_hash.trim();
    if tx_hash.is_empty() {
        return Err(ApiError::BadRequest("tx_hash is required".into()));
    }

    let intent = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, company_id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at FROM payment_intents WHERE id = $1 AND company_id = $2"
    ).bind(id).bind(company_id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;

    let network =
        Network::from_str(&intent.network).map_err(|e| ApiError::BadRequest(e.to_string()))?;

    if let Some(existing) = settlement_by_hash(&state, &network, tx_hash).await? {
        if existing.intent_id != intent.id {
            return Err(ApiError::Conflict(
                "tx_hash already used by another intent".into(),
            ));
        }
        return Ok(Json(existing));
    }

    if intent.status == "confirmed" {
        return Err(ApiError::Conflict("intent already confirmed".into()));
    }

    let provider = provider_for(&network)?;
    let settlement = provider
        .verify_settlement(&provider_intent(&intent, network.clone()), tx_hash)
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;

    let row = persist_settlement(&state, &intent, &network, &settlement).await?;
    Ok(Json(row))
}

async fn persist_settlement(
    state: &AppState,
    intent: &PaymentIntentRow,
    network: &Network,
    settlement: &Settlement,
) -> ApiResult<SettlementRow> {
    let mut tx = state.pool.begin().await?;
    let row = sqlx::query_as::<_, SettlementRow>(
        r#"INSERT INTO onchain_settlements (company_id, intent_id, network, tx_hash, confirmed, raw_status, confirmed_at)
           VALUES ($1,$2,$3,$4,$5,$6,$7)
           ON CONFLICT (network, tx_hash) DO NOTHING
           RETURNING id, company_id, intent_id, network, tx_hash, confirmed, raw_status, confirmed_at, created_at"#,
    )
    .bind(intent.company_id)
    .bind(intent.id)
    .bind(network.as_str())
    .bind(&settlement.tx_hash)
    .bind(settlement.confirmed)
    .bind(&settlement.raw_status)
    .bind(settlement.confirmed_at)
    .fetch_optional(&mut *tx)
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

    let row = match row {
        Some(row) => row,
        None => sqlx::query_as::<_, SettlementRow>(
            "SELECT id, company_id, intent_id, network, tx_hash, confirmed, raw_status, confirmed_at, created_at
             FROM onchain_settlements WHERE network = $1 AND tx_hash = $2",
        )
        .bind(network.as_str())
        .bind(&settlement.tx_hash)
        .fetch_one(&mut *tx)
        .await?,
    };

    tx.commit().await?;
    Ok(row)
}

pub async fn reconcile(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<ReconcileSummary>> {
    let intents = sqlx::query_as::<_, PaymentIntentRow>(
        "SELECT id, order_id, network, asset, amount, destination_address, reference, status, tx_hash, created_at, updated_at
         FROM payment_intents
         WHERE tx_hash IS NOT NULL AND status IN ('pending', 'failed')
         ORDER BY updated_at
         LIMIT 100",
    )
    .fetch_all(&state.pool)
    .await?;

    let mut summary = ReconcileSummary::default();
    for intent in intents {
        summary.checked += 1;
        let Some(tx_hash) = intent.tx_hash.clone() else {
            summary.skipped += 1;
            continue;
        };
        let network = match Network::from_str(&intent.network) {
            Ok(network) => network,
            Err(_) => {
                summary.skipped += 1;
                continue;
            }
        };
        let provider = match provider_for(&network) {
            Ok(provider) => provider,
            Err(_) => {
                summary.skipped += 1;
                continue;
            }
        };
        let settlement = match provider
            .verify_settlement(&provider_intent(&intent, network.clone()), &tx_hash)
            .await
        {
            Ok(settlement) => settlement,
            Err(_) => {
                summary.skipped += 1;
                continue;
            }
        };
        persist_settlement(&state, &intent, &network, &settlement).await?;
        if settlement.confirmed {
            summary.confirmed += 1;
        } else {
            summary.failed += 1;
        }
    }

    Ok(Json(summary))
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
