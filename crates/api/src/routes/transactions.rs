use axum::{
    Json,
    extract::{Query, State},
};
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::{
    auth::jwt::AuthUser,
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
    _auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<Transaction>>> {
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Transaction>(
        "SELECT id, amount, type, payment_method, description, responsible_user_id, order_id, purchase_id, created_at FROM transactions ORDER BY id DESC LIMIT $1 OFFSET $2"
    ).bind(limit).bind(offset).fetch_all(&state.pool).await?;
    Ok(Json(items))
}

pub async fn create(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(p): Json<CreateTransactionRequest>,
) -> ApiResult<Json<Transaction>> {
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
        r#"INSERT INTO transactions (amount, type, payment_method, description, responsible_user_id, order_id, purchase_id)
           VALUES ($1,$2,$3,$4,$5,$6,$7)
           RETURNING id, amount, type, payment_method, description, responsible_user_id, order_id, purchase_id, created_at"#
    )
    .bind(&p.amount).bind(&p.r#type).bind(&p.payment_method).bind(&p.description)
    .bind(claims.sub).bind(p.order_id).bind(p.purchase_id)
    .fetch_one(&state.pool).await?;
    Ok(Json(item))
}

pub async fn cashier(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<CashierView>> {
    let transactions = sqlx::query_as::<_, Transaction>(
        "SELECT id, amount, type, payment_method, description, responsible_user_id, order_id, purchase_id, created_at FROM transactions ORDER BY id DESC"
    ).fetch_all(&state.pool).await?;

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
