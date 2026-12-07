use axum::{Json, extract::State};

use crate::{
    auth::{
        jwt::{TokenResponse, create_token},
        password::{hash_password, verify_password},
    },
    error::{ApiError, ApiResult},
    models::user::{CreateUserRequest, LoginRequest, User, UserView},
    state::AppState,
};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> ApiResult<Json<UserView>> {
    if payload.name.trim().is_empty()
        || payload.email.trim().is_empty()
        || payload.password.len() < 6
    {
        return Err(ApiError::BadRequest("invalid name/email/password".into()));
    }
    let access = payload.access.unwrap_or_else(|| "EMPLOYEE".into());
    if !matches!(access.as_str(), "OWNER" | "MANAGER" | "EMPLOYEE" | "DEV") {
        return Err(ApiError::BadRequest("invalid access".into()));
    }
    let password_hash = hash_password(&payload.password)?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (name, surname, phone, email, password_hash, status, access)
        VALUES ($1, $2, $3, $4, $5, 'ACTIVE', $6)
        RETURNING id, name, surname, phone, email, password_hash, status, access, created_at, updated_at
        "#,
    )
    .bind(&payload.name)
    .bind(&payload.surname)
    .bind(&payload.phone)
    .bind(payload.email.to_lowercase())
    .bind(password_hash)
    .bind(access)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(user.into()))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> ApiResult<Json<TokenResponse>> {
    let user = sqlx::query_as::<_, User>(
        r#"SELECT id, name, surname, phone, email, password_hash, status, access, created_at, updated_at
           FROM users WHERE email = $1"#,
    )
    .bind(payload.email.to_lowercase())
    .fetch_optional(&state.pool)
    .await?
    .ok_or(ApiError::Unauthorized)?;

    if user.status != "ACTIVE" {
        return Err(ApiError::Unauthorized);
    }
    if !verify_password(&payload.password, &user.password_hash)? {
        return Err(ApiError::Unauthorized);
    }

    let token = create_token(user.id, &user.email, &user.access, &state.config.jwt_secret)?;
    Ok(Json(TokenResponse { token }))
}
