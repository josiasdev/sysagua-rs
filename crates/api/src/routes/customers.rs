use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::customer::{CreateCustomerRequest, Customer},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<Vec<Customer>>> {
    let items = sqlx::query_as::<_, Customer>(
        r#"SELECT id, name, phone, cnpj, active, street, number, neighborhood, city, state, created_at
           FROM customers ORDER BY id DESC"#,
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Customer>> {
    let item = sqlx::query_as::<_, Customer>(
        r#"SELECT id, name, phone, cnpj, active, street, number, neighborhood, city, state, created_at
           FROM customers WHERE id = $1"#,
    )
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
