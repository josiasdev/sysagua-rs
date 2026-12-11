use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::{ApiError, ApiResult},
    models::stock::{
        CreateStockMovementRequest, CreateStockRequest, Stock, StockHistory, StockView,
    },
    pagination::Pagination,
    state::AppState,
};

const STOCK_SELECT: &str = "SELECT id, company_id, product_id, initial_quantity, total_entries, total_withdrawals, created_at, updated_at FROM stock";

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<StockView>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Stock>(&format!(
        "{STOCK_SELECT} WHERE company_id = $1 ORDER BY id DESC LIMIT $2 OFFSET $3"
    ))
    .bind(company_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<StockView>> {
    let company_id = tenant::tenant_id(&auth)?;
    let item =
        sqlx::query_as::<_, Stock>(&format!("{STOCK_SELECT} WHERE id = $1 AND company_id = $2"))
            .bind(id)
            .bind(company_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or(ApiError::NotFound)?;
    Ok(Json(item.into()))
}

pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(p): Json<CreateStockRequest>,
) -> ApiResult<Json<StockView>> {
    let company_id = tenant::tenant_id(&auth)?;
    if p.initial_quantity < 0 {
        return Err(ApiError::BadRequest("initial_quantity must be >= 0".into()));
    }
    let item = sqlx::query_as::<_, Stock>(
        r#"INSERT INTO stock (company_id, product_id, initial_quantity) VALUES ($1,$2,$3)
           RETURNING id, company_id, product_id, initial_quantity, total_entries, total_withdrawals, created_at, updated_at"#
    ).bind(company_id).bind(p.product_id).bind(p.initial_quantity).fetch_one(&state.pool).await?;
    Ok(Json(item.into()))
}

pub async fn add_movement(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(p): Json<CreateStockMovementRequest>,
) -> ApiResult<Json<StockHistory>> {
    let company_id = tenant::tenant_id(&auth)?;
    if p.quantity <= 0 {
        return Err(ApiError::BadRequest("quantity must be > 0".into()));
    }
    if p.r#type != "ENTRY" && p.r#type != "WITHDRAWAL" {
        return Err(ApiError::BadRequest(
            "type must be ENTRY or WITHDRAWAL".into(),
        ));
    }

    let mut tx = state.pool.begin().await?;
    let stock = sqlx::query_as::<_, Stock>(&format!(
        "{STOCK_SELECT} WHERE id = $1 AND company_id = $2 FOR UPDATE"
    ))
    .bind(p.stock_id)
    .bind(company_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    let current = stock.initial_quantity + stock.total_entries - stock.total_withdrawals;
    if p.r#type == "WITHDRAWAL" && p.quantity > current {
        return Err(ApiError::BadRequest("insufficient stock".into()));
    }

    let (entries_delta, withdrawals_delta) = if p.r#type == "ENTRY" {
        (p.quantity, 0)
    } else {
        (0, p.quantity)
    };
    sqlx::query(
        "UPDATE stock SET total_entries = total_entries + $1, total_withdrawals = total_withdrawals + $2, updated_at = now() WHERE id = $3 AND company_id = $4"
    ).bind(entries_delta).bind(withdrawals_delta).bind(p.stock_id).bind(company_id).execute(&mut *tx).await?;

    let history = sqlx::query_as::<_, StockHistory>(
        r#"INSERT INTO stock_history (company_id, stock_id, responsible_user_id, type, quantity, description)
           VALUES ($1,$2,$3,$4,$5,$6)
           RETURNING id, company_id, stock_id, responsible_user_id, type, quantity, description, date"#,
    )
    .bind(company_id)
    .bind(p.stock_id)
    .bind(auth.0.sub)
    .bind(&p.r#type)
    .bind(p.quantity)
    .bind(&p.description)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(history))
}

pub async fn list_history(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(stock_id): Path<i64>,
) -> ApiResult<Json<Vec<StockHistory>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let items = sqlx::query_as::<_, StockHistory>(
        "SELECT id, company_id, stock_id, responsible_user_id, type, quantity, description, date FROM stock_history WHERE stock_id = $1 AND company_id = $2 ORDER BY date DESC"
    ).bind(stock_id).bind(company_id).fetch_all(&state.pool).await?;
    Ok(Json(items))
}
