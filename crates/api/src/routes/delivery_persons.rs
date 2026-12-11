use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::{ApiError, ApiResult},
    models::delivery_person::{
        CreateDeliveryPersonRequest, DeliveryPerson, UpdateDeliveryPersonRequest,
    },
    pagination::Pagination,
    state::AppState,
};

const SELECT: &str = "SELECT id, company_id, name, phone, active, created_at FROM delivery_persons";

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<DeliveryPerson>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, DeliveryPerson>(&format!(
        "{SELECT} WHERE company_id = $1 AND ($2::text IS NULL OR name ILIKE $2) ORDER BY id DESC LIMIT $3 OFFSET $4"
    ))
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
) -> ApiResult<Json<DeliveryPerson>> {
    let company_id = tenant::tenant_id(&auth)?;
    let item =
        sqlx::query_as::<_, DeliveryPerson>(&format!("{SELECT} WHERE id = $1 AND company_id = $2"))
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
    Json(p): Json<CreateDeliveryPersonRequest>,
) -> ApiResult<Json<DeliveryPerson>> {
    let company_id = tenant::tenant_id(&auth)?;
    if p.name.trim().is_empty() {
        return Err(ApiError::BadRequest("name is required".into()));
    }
    let item = sqlx::query_as::<_, DeliveryPerson>(
        "INSERT INTO delivery_persons (company_id, name, phone) VALUES ($1,$2,$3) RETURNING id, company_id, name, phone, active, created_at",
    )
    .bind(company_id)
    .bind(&p.name)
    .bind(&p.phone)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(item))
}

pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(p): Json<UpdateDeliveryPersonRequest>,
) -> ApiResult<Json<DeliveryPerson>> {
    let company_id = tenant::tenant_id(&auth)?;
    if let Some(name) = &p.name
        && name.trim().is_empty()
    {
        return Err(ApiError::BadRequest("name cannot be blank".into()));
    }
    let item = sqlx::query_as::<_, DeliveryPerson>(
        r#"UPDATE delivery_persons SET
             name = COALESCE($1, name),
             phone = COALESCE($2, phone),
             active = COALESCE($3, active)
           WHERE id = $4 AND company_id = $5
           RETURNING id, company_id, name, phone, active, created_at"#,
    )
    .bind(&p.name)
    .bind(&p.phone)
    .bind(p.active)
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
    let result =
        sqlx::query("UPDATE delivery_persons SET active = FALSE WHERE id = $1 AND company_id = $2")
            .bind(id)
            .bind(company_id)
            .execute(&state.pool)
            .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
