use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::customer::{CreateCustomerRequest, Customer, UpdateCustomerRequest},
    pagination::Pagination,
    state::AppState,
};

const SELECT: &str = "SELECT id, name, phone, cnpj, active, street, number, neighborhood, city, state, created_at FROM customers";

pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<Customer>>> {
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Customer>(&format!(
        "{SELECT} WHERE ($1::text IS NULL OR name ILIKE $1) ORDER BY id DESC LIMIT $2 OFFSET $3"
    ))
    .bind(pagination.search())
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Customer>> {
    let item = sqlx::query_as::<_, Customer>(&format!("{SELECT} WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(item))
}

pub async fn create(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(payload): Json<CreateCustomerRequest>,
) -> ApiResult<Json<Customer>> {
    if payload.name.trim().is_empty() {
        return Err(ApiError::BadRequest("name is required".into()));
    }
    let addr = payload.address.unwrap_or_default();
    let item = sqlx::query_as::<_, Customer>(
        r#"
        INSERT INTO customers (name, phone, cnpj, street, number, neighborhood, city, state)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, name, phone, cnpj, active, street, number, neighborhood, city, state, created_at
        "#,
    )
    .bind(&payload.name)
    .bind(&payload.phone)
    .bind(&payload.cnpj)
    .bind(&addr.street)
    .bind(&addr.number)
    .bind(&addr.neighborhood)
    .bind(&addr.city)
    .bind(&addr.state)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(item))
}

pub async fn update(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateCustomerRequest>,
) -> ApiResult<Json<Customer>> {
    if let Some(name) = &payload.name
        && name.trim().is_empty()
    {
        return Err(ApiError::BadRequest("name cannot be empty".into()));
    }
    let addr = payload.address.unwrap_or_default();
    let item = sqlx::query_as::<_, Customer>(
        r#"
        UPDATE customers SET
          name = COALESCE($1, name),
          phone = COALESCE($2, phone),
          cnpj = COALESCE($3, cnpj),
          active = COALESCE($4, active),
          street = COALESCE($5, street),
          number = COALESCE($6, number),
          neighborhood = COALESCE($7, neighborhood),
          city = COALESCE($8, city),
          state = COALESCE($9, state)
        WHERE id = $10
        RETURNING id, name, phone, cnpj, active, street, number, neighborhood, city, state, created_at
        "#,
    )
    .bind(&payload.name)
    .bind(&payload.phone)
    .bind(&payload.cnpj)
    .bind(payload.active)
    .bind(&addr.street)
    .bind(&addr.number)
    .bind(&addr.neighborhood)
    .bind(&addr.city)
    .bind(&addr.state)
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(Json(item))
}

pub async fn deactivate(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let result = sqlx::query("UPDATE customers SET active = false WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
