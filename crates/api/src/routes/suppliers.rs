use axum::{
    Json,
    extract::{Path, State},
};

use crate::{
    auth::jwt::AuthUser,
    error::{ApiError, ApiResult},
    models::supplier::{CreateSupplierRequest, Supplier},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<Vec<Supplier>>> {
    let items = sqlx::query_as::<_, Supplier>(
        "SELECT id, social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, active, street, number, neighborhood, city, state FROM suppliers ORDER BY id DESC"
    ).fetch_all(&state.pool).await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Supplier>> {
    let item = sqlx::query_as::<_, Supplier>(
        "SELECT id, social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, active, street, number, neighborhood, city, state FROM suppliers WHERE id = $1"
    ).bind(id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    Ok(Json(item))
}

pub async fn create(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(p): Json<CreateSupplierRequest>,
) -> ApiResult<Json<Supplier>> {
    if p.social_reason.trim().is_empty() {
        return Err(ApiError::BadRequest("social_reason is required".into()));
    }
    let addr = p.address.unwrap_or_default();
    let item = sqlx::query_as::<_, Supplier>(
        r#"INSERT INTO suppliers (social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, street, number, neighborhood, city, state)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
           RETURNING id, social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, active, street, number, neighborhood, city, state"#
    )
    .bind(&p.social_reason).bind(&p.trade_name).bind(&p.cnpj).bind(&p.phone)
    .bind(&p.state_registration).bind(&p.municipal_registration)
    .bind(&addr.street).bind(&addr.number).bind(&addr.neighborhood).bind(&addr.city).bind(&addr.state)
    .fetch_one(&state.pool).await?;
    Ok(Json(item))
}
