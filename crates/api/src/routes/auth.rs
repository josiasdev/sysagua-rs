use axum::{Json, extract::State};

use crate::{
    auth::{
        jwt::{TokenResponse, create_token},
        password::{hash_password, verify_password},
    },
    error::{ApiError, ApiResult},
    models::user::{CreateUserRequest, LoginRequest, SignupRequest, User, UserView},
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
    // Public registration always creates an EMPLOYEE. OWNER/MANAGER are
    // provisioned by an administrator (see `seed_owner`).
    let access = "EMPLOYEE";
    let password_hash = hash_password(&payload.password)?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (name, surname, phone, email, password_hash, status, access)
        VALUES ($1, $2, $3, $4, $5, 'ACTIVE', $6)
        RETURNING id, company_id, name, surname, phone, email, password_hash, status, access, created_at, updated_at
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
        r#"SELECT id, company_id, name, surname, phone, email, password_hash, status, access, created_at, updated_at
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

    let token = create_token(
        user.id,
        &user.email,
        &user.access,
        user.company_id,
        &state.config.jwt_secret,
    )?;
    Ok(Json(TokenResponse { token }))
}

pub async fn seed_owner(pool: &sqlx::PgPool, email: &str, password: &str) -> ApiResult<bool> {
    let owners: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE access = 'OWNER'")
        .fetch_one(pool)
        .await?;
    if owners > 0 {
        return Ok(false);
    }
    if password.len() < 8 {
        return Err(ApiError::BadRequest(
            "FIRST_OWNER_PASSWORD must have at least 8 chars".into(),
        ));
    }
    let company_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO companies (name, status) VALUES ('SysAgua', 'ACTIVE') RETURNING id"#,
    )
    .fetch_one(pool)
    .await?;
    let password_hash = hash_password(password)?;
    sqlx::query(
        r#"INSERT INTO users (company_id, name, email, password_hash, status, access)
           VALUES ($1, 'Owner', $2, $3, 'ACTIVE', 'OWNER')"#,
    )
    .bind(company_id)
    .bind(email.to_lowercase())
    .bind(password_hash)
    .execute(pool)
    .await?;
    Ok(true)
}

pub async fn signup(
    State(state): State<AppState>,
    Json(payload): Json<SignupRequest>,
) -> ApiResult<Json<TokenResponse>> {
    if payload.company_name.trim().is_empty()
        || payload.name.trim().is_empty()
        || payload.email.trim().is_empty()
        || payload.password.len() < 8
    {
        return Err(ApiError::BadRequest(
            "invalid company_name/name/email/password (min 8 chars)".into(),
        ));
    }

    let company_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO companies (name, phone, status) VALUES ($1, $2, 'ACTIVE') RETURNING id"#,
    )
    .bind(payload.company_name.trim())
    .bind(
        payload
            .phone
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .fetch_one(&state.pool)
    .await?;

    let password_hash = hash_password(&payload.password)?;
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (company_id, name, email, password_hash, status, access)
        VALUES ($1, $2, $3, $4, 'ACTIVE', 'OWNER')
        RETURNING id, company_id, name, surname, phone, email, password_hash, status, access, created_at, updated_at
        "#,
    )
    .bind(company_id)
    .bind(payload.name.trim())
    .bind(payload.email.to_lowercase())
    .bind(password_hash)
    .fetch_one(&state.pool)
    .await?;

    if let Some(company_id) = user.company_id {
        let _ = crate::routes::billing::ensure_trial_for_company(&state.pool, company_id).await;
    }

    let token = create_token(
        user.id,
        &user.email,
        &user.access,
        user.company_id,
        &state.config.jwt_secret,
    )?;
    Ok(Json(TokenResponse { token }))
}
