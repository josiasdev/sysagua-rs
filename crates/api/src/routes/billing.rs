use axum::{Json, extract::State, http::HeaderMap};
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::{
    auth::{jwt::AuthUser, tenant},
    billing::{BillingConfig, create_checkout, webhook_authorized},
    error::{ApiError, ApiResult},
    models::subscription::{
        BillingPayment, CheckoutRequest, CheckoutResponse, Plan, Subscription, WebhookRequest,
    },
    state::AppState,
};

pub async fn list_plans(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<Vec<Plan>>> {
    let plans = sqlx::query_as::<_, Plan>("SELECT id, code, name, price_cents, interval_months, active FROM plans WHERE active ORDER BY price_cents")
        .fetch_all(&state.pool).await?;
    Ok(Json(plans))
}

pub async fn my_subscription(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<Option<Subscription>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let sub = sqlx::query_as::<_, Subscription>(
        "SELECT id, company_id, plan_id, status, trial_ends_at, current_period_end, provider, provider_subscription_id, created_at, updated_at FROM subscriptions WHERE company_id = $1"
    ).bind(company_id).fetch_optional(&state.pool).await?;
    Ok(Json(sub))
}

pub async fn checkout(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(p): Json<CheckoutRequest>,
) -> ApiResult<Json<CheckoutResponse>> {
    let company_id = tenant::tenant_id(&auth)?;
    let method = p.method.to_uppercase();
    if !["PIX", "CREDIT_CARD", "DEBIT_CARD", "BOLETO"].contains(&method.as_str()) {
        return Err(ApiError::BadRequest("invalid payment method".into()));
    }

    let plan = sqlx::query_as::<_, Plan>("SELECT id, code, name, price_cents, interval_months, active FROM plans WHERE code = $1 AND active")
        .bind(p.plan_code.to_uppercase())
        .fetch_optional(&state.pool).await?
        .ok_or(ApiError::NotFound)?;

    let sub = ensure_subscription(&state.pool, company_id, plan.id).await?;
    let company_name: String = sqlx::query_scalar("SELECT name FROM companies WHERE id = $1")
        .bind(company_id)
        .fetch_one(&state.pool)
        .await?;

    let config = BillingConfig {
        provider: state.config.billing_provider.clone(),
        _asaas_api_url: std::env::var("ASAAS_API_URL").ok(),
        _asaas_api_key: std::env::var("ASAAS_API_KEY").ok(),
        webhook_token: state.config.billing_webhook_token.clone(),
    };
    let result = create_checkout(
        &config,
        &company_name,
        &plan.name,
        plan.price_cents,
        &method,
    );

    let payment = sqlx::query_as::<_, BillingPayment>(
        r#"INSERT INTO billing_payments (subscription_id, company_id, method, amount_cents, status, provider_charge_id, checkout_url)
           VALUES ($1,$2,$3,$4,'PENDING',$5,$6)
           RETURNING id, subscription_id, company_id, method, amount_cents, status, provider_charge_id, checkout_url, paid_at, created_at"#
    )
    .bind(sub.id).bind(company_id).bind(&method).bind(plan.price_cents)
    .bind(&result.provider_charge_id).bind(&result.checkout_url)
    .fetch_one(&state.pool).await?;

    Ok(Json(CheckoutResponse {
        payment_id: payment.id,
        checkout_url: result.checkout_url,
        status: payment.status,
    }))
}

pub async fn webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(p): Json<WebhookRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let token = headers.get("x-webhook-token").and_then(|v| v.to_str().ok());
    let config = BillingConfig {
        provider: state.config.billing_provider.clone(),
        _asaas_api_url: None,
        _asaas_api_key: None,
        webhook_token: state.config.billing_webhook_token.clone(),
    };
    if !webhook_authorized(&config, token) {
        return Err(ApiError::Unauthorized);
    }

    let payment = sqlx::query_as::<_, BillingPayment>(
        "SELECT id, subscription_id, company_id, method, amount_cents, status, provider_charge_id, checkout_url, paid_at, created_at FROM billing_payments WHERE provider_charge_id = $1"
    ).bind(&p.provider_charge_id).fetch_optional(&state.pool).await?
    .ok_or(ApiError::NotFound)?;

    if p.status.to_uppercase() == "CONFIRMED" || p.status.to_uppercase() == "RECEIVED" {
        sqlx::query("UPDATE billing_payments SET status='CONFIRMED', paid_at=now() WHERE id=$1")
            .bind(payment.id)
            .execute(&state.pool)
            .await?;
        sqlx::query("UPDATE subscriptions SET status='ACTIVE', current_period_end = now() + interval '30 days', updated_at=now() WHERE id=$1")
            .bind(payment.subscription_id).execute(&state.pool).await?;
    }
    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn ensure_subscription(
    pool: &sqlx::PgPool,
    company_id: Uuid,
    plan_id: i32,
) -> ApiResult<Subscription> {
    if let Some(existing) = sqlx::query_as::<_, Subscription>(
        "SELECT id, company_id, plan_id, status, trial_ends_at, current_period_end, provider, provider_subscription_id, created_at, updated_at FROM subscriptions WHERE company_id = $1"
    ).bind(company_id).fetch_optional(pool).await? {
        return Ok(existing);
    }
    let trial_end = Utc::now() + Duration::days(14);
    let sub = sqlx::query_as::<_, Subscription>(
        r#"INSERT INTO subscriptions (company_id, plan_id, status, trial_ends_at, current_period_end)
           VALUES ($1,$2,'TRIALING',$3,$3)
           RETURNING id, company_id, plan_id, status, trial_ends_at, current_period_end, provider, provider_subscription_id, created_at, updated_at"#
    ).bind(company_id).bind(plan_id).bind(trial_end).fetch_one(pool).await?;
    Ok(sub)
}

pub async fn ensure_trial_for_company(pool: &sqlx::PgPool, company_id: Uuid) -> ApiResult<()> {
    let plan_id: Option<i32> =
        sqlx::query_scalar("SELECT id FROM plans WHERE code='BASIC' AND active LIMIT 1")
            .fetch_optional(pool)
            .await?;
    if let Some(plan_id) = plan_id {
        let _ = ensure_subscription(pool, company_id, plan_id).await?;
    }
    Ok(())
}
