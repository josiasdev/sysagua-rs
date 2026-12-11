use axum::{Json, extract::State};

use crate::{
    auth::jwt::AuthUser,
    error::ApiResult,
    models::user::{User, UserView},
    state::AppState,
};

pub async fn me(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> ApiResult<Json<UserView>> {
    let user = sqlx::query_as::<_, User>(
        r#"SELECT id, company_id, name, surname, phone, email, password_hash, status, access, created_at, updated_at
           FROM users WHERE id = $1"#,
    )
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(user.into()))
}

pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<Vec<UserView>>> {
    let users = sqlx::query_as::<_, User>(
        r#"SELECT id, company_id, name, surname, phone, email, password_hash, status, access, created_at, updated_at
           FROM users ORDER BY created_at DESC"#,
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(users.into_iter().map(Into::into).collect()))
}
