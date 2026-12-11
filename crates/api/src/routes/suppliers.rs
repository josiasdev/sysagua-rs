use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::{ApiError, ApiResult},
    models::supplier::{CreateSupplierRequest, Supplier, UpdateSupplierRequest},
    pagination::Pagination,
    state::AppState,
};

const SELECT: &str = "SELECT id, company_id, social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, active, street, number, neighborhood, city, state FROM suppliers";

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<Supplier>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Supplier>(&format!(
        "{SELECT} WHERE company_id = $1 AND ($2::text IS NULL OR social_reason ILIKE $2) ORDER BY id DESC LIMIT $3 OFFSET $4"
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
) -> ApiResult<Json<Supplier>> {
    let company_id = tenant::tenant_id(&auth)?;
    let item =
        sqlx::query_as::<_, Supplier>(&format!("{SELECT} WHERE id = $1 AND company_id = $2"))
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
    Json(p): Json<CreateSupplierRequest>,
) -> ApiResult<Json<Supplier>> {
    let company_id = tenant::tenant_id(&auth)?;
    if p.social_reason.trim().is_empty() {
        return Err(ApiError::BadRequest("social_reason is required".into()));
    }
    let addr = p.address.unwrap_or_default();
    let item = sqlx::query_as::<_, Supplier>(
        r#"INSERT INTO suppliers (company_id, social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, street, number, neighborhood, city, state)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)
           RETURNING id, company_id, social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, active, street, number, neighborhood, city, state"#
    )
    .bind(company_id)
    .bind(&p.social_reason).bind(&p.trade_name).bind(&p.cnpj).bind(&p.phone)
    .bind(&p.state_registration).bind(&p.municipal_registration)
    .bind(&addr.street).bind(&addr.number).bind(&addr.neighborhood).bind(&addr.city).bind(&addr.state)
    .fetch_one(&state.pool).await?;
    Ok(Json(item))
}

pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(p): Json<UpdateSupplierRequest>,
) -> ApiResult<Json<Supplier>> {
    let company_id = tenant::tenant_id(&auth)?;
    if let Some(reason) = &p.social_reason
        && reason.trim().is_empty()
    {
        return Err(ApiError::BadRequest("social_reason cannot be empty".into()));
    }
    let addr = p.address.unwrap_or_default();
    let item = sqlx::query_as::<_, Supplier>(
        r#"UPDATE suppliers SET
             social_reason = COALESCE($1, social_reason),
             trade_name = COALESCE($2, trade_name),
             cnpj = COALESCE($3, cnpj),
             phone = COALESCE($4, phone),
             state_registration = COALESCE($5, state_registration),
             municipal_registration = COALESCE($6, municipal_registration),
             active = COALESCE($7, active),
             street = COALESCE($8, street),
             number = COALESCE($9, number),
             neighborhood = COALESCE($10, neighborhood),
             city = COALESCE($11, city),
             state = COALESCE($12, state)
           WHERE id = $13 AND company_id = $14
           RETURNING id, company_id, social_reason, trade_name, cnpj, phone, state_registration, municipal_registration, active, street, number, neighborhood, city, state"#
    )
    .bind(&p.social_reason).bind(&p.trade_name).bind(&p.cnpj).bind(&p.phone)
    .bind(&p.state_registration).bind(&p.municipal_registration).bind(p.active)
    .bind(&addr.street).bind(&addr.number).bind(&addr.neighborhood).bind(&addr.city).bind(&addr.state)
    .bind(id).bind(company_id)
    .fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    Ok(Json(item))
}

pub async fn deactivate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let company_id = tenant::tenant_id(&auth)?;
    let result =
        sqlx::query("UPDATE suppliers SET active = false WHERE id = $1 AND company_id = $2")
            .bind(id)
            .bind(company_id)
            .execute(&state.pool)
            .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
