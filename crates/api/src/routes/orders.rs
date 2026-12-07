use axum::{
    Json,
    extract::{Path, State},
};
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::order::{CreateOrderRequest, Order, OrderView, ProductOrder},
    state::AppState,
};

fn zero() -> BigDecimal {
    BigDecimal::from_str("0").unwrap()
}

pub async fn list(State(state): State<AppState>, _auth: AuthUser) -> ApiResult<Json<Vec<Order>>> {
    let items = sqlx::query_as::<_, Order>(
        "SELECT id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at FROM orders ORDER BY id DESC"
    ).fetch_all(&state.pool).await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<OrderView>> {
    let order = sqlx::query_as::<_, Order>(
        "SELECT id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at FROM orders WHERE id = $1"
    ).bind(id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    let items = sqlx::query_as::<_, ProductOrder>(
        "SELECT id, order_id, product_id, quantity, unit_price, total FROM product_orders WHERE order_id = $1 ORDER BY id"
    ).bind(id).fetch_all(&state.pool).await?;
    Ok(Json(OrderView { order, items }))
}

pub async fn create(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(p): Json<CreateOrderRequest>,
) -> ApiResult<Json<OrderView>> {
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
    let paid = p.paid_amount.clone().unwrap_or_else(zero);
    let balance = total.clone() - paid.clone();

    let mut tx = state.pool.begin().await?;
    let order = sqlx::query_as::<_, Order>(
        r#"INSERT INTO orders (customer_id, delivery_person_id, total, paid_amount, balance, payment_method, payment_status, description)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
           RETURNING id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at"#
    )
    .bind(p.customer_id).bind(p.delivery_person_id).bind(&total).bind(&paid).bind(&balance)
    .bind(&p.payment_method).bind(&p.payment_status).bind(&p.description)
    .fetch_one(&mut *tx).await?;

    let mut items = Vec::new();
    for it in &p.items {
        let item_total = it.unit_price.clone() * BigDecimal::from(it.quantity);
        let row = sqlx::query_as::<_, ProductOrder>(
            r#"INSERT INTO product_orders (order_id, product_id, quantity, unit_price, total)
               VALUES ($1,$2,$3,$4,$5)
               RETURNING id, order_id, product_id, quantity, unit_price, total"#,
        )
        .bind(order.id)
        .bind(it.product_id)
        .bind(it.quantity)
        .bind(&it.unit_price)
        .bind(&item_total)
        .fetch_one(&mut *tx)
        .await?;
        items.push(row);
    }
    tx.commit().await?;
    Ok(Json(OrderView { order, items }))
}
