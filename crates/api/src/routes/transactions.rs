use axum::{
    Json,
    extract::{Query, State},
};
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::{ApiError, ApiResult},
    models::transaction::{CashierView, CreateTransactionRequest, Transaction},
    pagination::Pagination,
    state::AppState,
};

fn zero() -> BigDecimal {
    BigDecimal::from_str("0").unwrap()
}

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<Transaction>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Transaction>(
        "SELECT id, company_id, amount, type, payment_method, description, responsible_user_id, order_id, purchase_id, created_at FROM transactions WHERE company_id = $1 ORDER BY id DESC LIMIT $2 OFFSET $3"
    ).bind(company_id).bind(limit).bind(offset).fetch_all(&state.pool).await?;
    Ok(Json(items))
}

pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(p): Json<CreateTransactionRequest>,
) -> ApiResult<Json<Transaction>> {
    let company_id = tenant::tenant_id(&auth)?;
    if p.amount <= zero() {
        return Err(ApiError::BadRequest("amount must be > 0".into()));
    }
    if p.r#type != "INCOME" && p.r#type != "EXPENSE" {
        return Err(ApiError::BadRequest(
            "type must be INCOME or EXPENSE".into(),
        ));
    }
    if p.description.trim().is_empty() {
        return Err(ApiError::BadRequest("description is required".into()));
    }

    let item = sqlx::query_as::<_, Transaction>(
        r#"INSERT INTO transactions (company_id, amount, type, payment_method, description, responsible_user_id, order_id, purchase_id)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
           RETURNING id, company_id, amount, type, payment_method, description, responsible_user_id, order_id, purchase_id, created_at"#
    )
    .bind(company_id)
    .bind(&p.amount).bind(&p.r#type).bind(&p.payment_method).bind(&p.description)
    .bind(auth.0.sub).bind(p.order_id).bind(p.purchase_id)
    .fetch_one(&state.pool).await?;
    Ok(Json(item))
}

pub async fn cashier(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<CashierView>> {
    let company_id = tenant::tenant_id(&auth)?;
    let transactions = sqlx::query_as::<_, Transaction>(
        "SELECT id, company_id, amount, type, payment_method, description, responsible_user_id, order_id, purchase_id, created_at FROM transactions WHERE company_id = $1 ORDER BY id DESC"
    ).bind(company_id).fetch_all(&state.pool).await?;

    let mut balance = zero();
    for t in &transactions {
        if t.r#type == "INCOME" {
            balance += t.amount.clone();
        } else if t.r#type == "EXPENSE" {
            balance -= t.amount.clone();
        }
    }
    Ok(Json(CashierView {
        balance,
        transactions,
    }))
}
