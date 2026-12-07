use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::delivery_person::{CreateDeliveryPersonRequest, DeliveryPerson},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<Vec<DeliveryPerson>>> {
    let items = sqlx::query_as::<_, DeliveryPerson>(
        "SELECT id, name, phone, active, created_at FROM delivery_persons ORDER BY id DESC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<DeliveryPerson>> {
    let item = sqlx::query_as::<_, DeliveryPerson>(
        "SELECT id, name, phone, active, created_at FROM delivery_persons WHERE id = $1",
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
    Json(p): Json<CreateDeliveryPersonRequest>,
) -> ApiResult<Json<DeliveryPerson>> {
    if p.name.trim().is_empty() {
        return Err(ApiError::BadRequest("name is required".into()));
    }
    let item = sqlx::query_as::<_, DeliveryPerson>(
        "INSERT INTO delivery_persons (name, phone) VALUES ($1,$2) RETURNING id, name, phone, active, created_at"
    ).bind(&p.name).bind(&p.phone).fetch_one(&state.pool).await?;
    Ok(Json(item))
}
