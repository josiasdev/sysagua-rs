use axum::{
    Json,
    extract::{Path, Query, State},
};
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::purchase::{CreatePurchaseRequest, ProductPurchase, Purchase, PurchaseView},
    pagination::Pagination,
    services::inventory,
    state::AppState,
};

fn zero() -> BigDecimal {
    BigDecimal::from_str("0").unwrap()
}

pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<Purchase>>> {
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Purchase>(
        "SELECT id, supplier_id, active, total, paid_amount, balance, payment_method, payment_status, description, nfe, entry_at, created_at, finished_at, canceled_at FROM purchases ORDER BY id DESC LIMIT $1 OFFSET $2"
    ).bind(limit).bind(offset).fetch_all(&state.pool).await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<PurchaseView>> {
    let purchase = sqlx::query_as::<_, Purchase>(
        "SELECT id, supplier_id, active, total, paid_amount, balance, payment_method, payment_status, description, nfe, entry_at, created_at, finished_at, canceled_at FROM purchases WHERE id = $1"
    ).bind(id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    let items = sqlx::query_as::<_, ProductPurchase>(
        "SELECT id, purchase_id, product_id, quantity, unit_price, total FROM product_purchases WHERE purchase_id = $1 ORDER BY id"
    ).bind(id).fetch_all(&state.pool).await?;
    Ok(Json(PurchaseView { purchase, items }))
}

pub async fn create(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(p): Json<CreatePurchaseRequest>,
) -> ApiResult<Json<PurchaseView>> {
    if p.items.is_empty() {
        return Err(ApiError::BadRequest("items are required".into()));
    }
    let mut total = zero();
    for it in &p.items {
        if it.quantity <= 0 {
            return Err(ApiError::BadRequest("quantity must be > 0".into()));
        }
        total += it.unit_price.clone() * BigDecimal::from(it.quantity);
    }
    let mut paid = p.paid_amount.clone().unwrap_or_else(zero);
    if p.payment_status.as_deref() == Some("PAID") && p.paid_amount.is_none() {
        paid = total.clone();
    }
    let balance = total.clone() - paid.clone();

    let mut tx = state.pool.begin().await?;
    let purchase = sqlx::query_as::<_, Purchase>(
        r#"INSERT INTO purchases (supplier_id, total, paid_amount, balance, payment_method, payment_status, description, nfe, entry_at)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,now())
           RETURNING id, supplier_id, active, total, paid_amount, balance, payment_method, payment_status, description, nfe, entry_at, created_at, finished_at, canceled_at"#
    )
    .bind(p.supplier_id).bind(&total).bind(&paid).bind(&balance)
    .bind(&p.payment_method).bind(&p.payment_status).bind(&p.description).bind(&p.nfe)
    .fetch_one(&mut *tx).await?;

    let mut items = Vec::new();
    for it in &p.items {
        let item_total = it.unit_price.clone() * BigDecimal::from(it.quantity);
        let row = sqlx::query_as::<_, ProductPurchase>(
            r#"INSERT INTO product_purchases (purchase_id, product_id, quantity, unit_price, total)
               VALUES ($1,$2,$3,$4,$5)
               RETURNING id, purchase_id, product_id, quantity, unit_price, total"#,
        )
        .bind(purchase.id)
        .bind(it.product_id)
        .bind(it.quantity)
        .bind(&it.unit_price)
        .bind(&item_total)
        .fetch_one(&mut *tx)
        .await?;
        items.push(row);
    }

    for it in &p.items {
        inventory::add_stock(
            &mut tx,
            it.product_id,
            it.quantity,
            Some(claims.sub),
            &format!("Compra #{}", purchase.id),
        )
        .await?;
    }

    inventory::register_cash(
        &mut tx,
        inventory::CashEntry {
            amount: &paid,
            kind: "EXPENSE",
            payment_method: p.payment_method.as_deref(),
            description: &format!("Compra #{}", purchase.id),
            user_id: Some(claims.sub),
            order_id: None,
            purchase_id: Some(purchase.id),
        },
    )
    .await?;

    tx.commit().await?;
    Ok(Json(PurchaseView { purchase, items }))
}

pub async fn update(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<i64>,
    Json(p): Json<crate::models::purchase::UpdatePurchaseRequest>,
) -> ApiResult<Json<Purchase>> {
    if let Some(status) = &p.payment_status
        && !matches!(status.as_str(), "PAID" | "PENDING" | "CANCELED")
    {
        return Err(ApiError::BadRequest("invalid payment_status".into()));
    }

    let mut tx = state.pool.begin().await?;
    let current = sqlx::query_as::<_, Purchase>(
        "SELECT id, supplier_id, active, total, paid_amount, balance, payment_method, payment_status, description, nfe, entry_at, created_at, finished_at, canceled_at FROM purchases WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    let total = current.total.clone().unwrap_or_else(zero);
    let mut paid = p
        .paid_amount
        .clone()
        .or(current.paid_amount.clone())
        .unwrap_or_else(zero);
    if p.payment_status.as_deref() == Some("PAID") && p.paid_amount.is_none() {
        paid = total.clone();
    }
    let balance = total - paid.clone();

    let previous_paid = current.paid_amount.clone().unwrap_or_else(zero);
    let payment_method = p.payment_method.clone().or(current.payment_method.clone());

    let item = sqlx::query_as::<_, Purchase>(
        r#"UPDATE purchases SET
             payment_status = COALESCE($1, payment_status),
             payment_method = COALESCE($2, payment_method),
             paid_amount = $3,
             balance = $4,
             description = COALESCE($5, description),
             nfe = COALESCE($6, nfe),
             finished_at = CASE WHEN COALESCE($1, payment_status) = 'PAID' THEN now() ELSE finished_at END,
             canceled_at = CASE WHEN COALESCE($1, payment_status) = 'CANCELED' THEN now() ELSE canceled_at END
           WHERE id = $7
           RETURNING id, supplier_id, active, total, paid_amount, balance, payment_method, payment_status, description, nfe, entry_at, created_at, finished_at, canceled_at"#,
    )
    .bind(&p.payment_status)
    .bind(&payment_method)
    .bind(&paid)
    .bind(&balance)
    .bind(&p.description)
    .bind(&p.nfe)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;

    let delta = paid.clone() - previous_paid;
    inventory::register_cash(
        &mut tx,
        inventory::CashEntry {
            amount: &delta,
            kind: "EXPENSE",
            payment_method: payment_method.as_deref(),
            description: &format!("Compra #{id}"),
            user_id: Some(claims.sub),
            order_id: None,
            purchase_id: Some(id),
        },
    )
    .await?;

    tx.commit().await?;
    Ok(Json(item))
}
