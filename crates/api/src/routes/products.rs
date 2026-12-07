use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::product::{CreateProductRequest, Product},
    state::AppState,
};

pub async fn list(State(state): State<AppState>, _auth: AuthUser) -> ApiResult<Json<Vec<Product>>> {
    let items = sqlx::query_as::<_, Product>(
        r#"SELECT id, name, price, cost, unit, brand, category_id, line_id, ncm, active, created_at, updated_at
           FROM products ORDER BY id DESC"#,
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Product>> {
    let item = sqlx::query_as::<_, Product>(
        r#"SELECT id, name, price, cost, unit, brand, category_id, line_id, ncm, active, created_at, updated_at
           FROM products WHERE id = $1"#,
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
    Json(payload): Json<CreateProductRequest>,
) -> ApiResult<Json<Product>> {
    if payload.name.trim().is_empty() || payload.unit.trim().is_empty() {
        return Err(ApiError::BadRequest("name and unit are required".into()));
    }
    let item = sqlx::query_as::<_, Product>(
        r#"
        INSERT INTO products (name, price, cost, unit, brand, category_id, line_id, ncm)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, name, price, cost, unit, brand, category_id, line_id, ncm, active, created_at, updated_at
        "#,
    )
    .bind(&payload.name)
    .bind(&payload.price)
    .bind(&payload.cost)
    .bind(&payload.unit)
    .bind(&payload.brand)
    .bind(payload.category_id)
    .bind(payload.line_id)
    .bind(&payload.ncm)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(item))
}
