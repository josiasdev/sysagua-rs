use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::{ApiError, ApiResult},
    models::product::{CreateProductRequest, Product, UpdateProductRequest},
    pagination::Pagination,
    state::AppState,
};

const SELECT: &str = r#"SELECT id, company_id, name, price, cost, unit, brand, category_id, line_id, ncm, active, created_at, updated_at
           FROM products"#;

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<Product>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Product>(
        r#"SELECT id, company_id, name, price, cost, unit, brand, category_id, line_id, ncm, active, created_at, updated_at
           FROM products
           WHERE company_id = $1 AND ($2::text IS NULL OR name ILIKE $2)
           ORDER BY id DESC LIMIT $3 OFFSET $4"#,
    )
    .bind(company_id)
    .bind(pagination.search())
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Product>> {
    let company_id = tenant::tenant_id(&auth)?;
    let item = sqlx::query_as::<_, Product>(&format!("{SELECT} WHERE id = $1 AND company_id = $2"))
        .bind(id)
        .bind(company_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(item))
}

pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateProductRequest>,
) -> ApiResult<Json<Product>> {
    let company_id = tenant::tenant_id(&auth)?;
    if payload.name.trim().is_empty() || payload.unit.trim().is_empty() {
        return Err(ApiError::BadRequest("name and unit are required".into()));
    }
    let item = sqlx::query_as::<_, Product>(
        r#"
        INSERT INTO products (company_id, name, price, cost, unit, brand, category_id, line_id, ncm)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING id, company_id, name, price, cost, unit, brand, category_id, line_id, ncm, active, created_at, updated_at
        "#,
    )
    .bind(company_id)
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

pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateProductRequest>,
) -> ApiResult<Json<Product>> {
    let company_id = tenant::tenant_id(&auth)?;
    let item = sqlx::query_as::<_, Product>(
        r#"UPDATE products SET
             name = COALESCE($1, name),
             price = COALESCE($2, price),
             cost = COALESCE($3, cost),
             unit = COALESCE($4, unit),
             brand = COALESCE($5, brand),
             category_id = COALESCE($6, category_id),
             line_id = COALESCE($7, line_id),
             ncm = COALESCE($8, ncm),
             active = COALESCE($9, active),
             updated_at = now()
           WHERE id = $10 AND company_id = $11
           RETURNING id, company_id, name, price, cost, unit, brand, category_id, line_id, ncm, active, created_at, updated_at"#,
    )
    .bind(&payload.name)
    .bind(&payload.price)
    .bind(&payload.cost)
    .bind(&payload.unit)
    .bind(&payload.brand)
    .bind(payload.category_id)
    .bind(payload.line_id)
    .bind(&payload.ncm)
    .bind(payload.active)
    .bind(id)
    .bind(company_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(Json(item))
}

pub async fn deactivate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let company_id = tenant::tenant_id(&auth)?;
    let result = sqlx::query(
        "UPDATE products SET active = false, updated_at = now() WHERE id = $1 AND company_id = $2",
    )
    .bind(id)
    .bind(company_id)
    .execute(&state.pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
