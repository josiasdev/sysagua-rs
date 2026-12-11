use axum::{
    Json,
    extract::{Request, State},
    http::{Method, StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{auth::jwt::decode_token, state::AppState};

const WRITE_ROLES: [&str; 2] = ["OWNER", "MANAGER"];

fn deny(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({ "error": message }))).into_response()
}

pub async fn rbac(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let method = req.method().clone();

    let is_public = path == "/"
        || path == "/health"
        || path.starts_with("/api/auth/")
        || path.starts_with("/api/billing/webhook")
        || matches!(method, Method::GET | Method::HEAD | Method::OPTIONS);

    if is_public {
        return next.run(req).await;
    }

    let Some(header) = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return deny(StatusCode::UNAUTHORIZED, "unauthorized");
    };
    let Some(token) = header.strip_prefix("Bearer ") else {
        return deny(StatusCode::UNAUTHORIZED, "unauthorized");
    };
    let Ok(claims) = decode_token(token, &state.config.jwt_secret) else {
        return deny(StatusCode::UNAUTHORIZED, "unauthorized");
    };
    if !WRITE_ROLES.contains(&claims.access.as_str()) {
        return deny(StatusCode::FORBIDDEN, "forbidden");
    }

    // Soft subscription gate: block writes when trial expired / past due (billing routes exempt).
    if !path.starts_with("/api/billing/")
        && let Some(company_id) = claims.company_id
        && let Ok(Some((status, trial_ends_at, current_period_end))) =
            sqlx::query_as::<_, (
                String,
                Option<chrono::DateTime<chrono::Utc>>,
                Option<chrono::DateTime<chrono::Utc>>,
            )>(
                "SELECT status, trial_ends_at, current_period_end FROM subscriptions WHERE company_id = $1",
            )
            .bind(company_id)
            .fetch_optional(&state.pool)
            .await
    {
        let now = chrono::Utc::now();
        let blocked = match status.as_str() {
            "PAST_DUE" | "CANCELED" => true,
            "TRIALING" => trial_ends_at.map(|d| d < now).unwrap_or(false),
            "ACTIVE" => current_period_end.map(|d| d < now).unwrap_or(false),
            _ => false,
        };
        if blocked {
            return deny(StatusCode::PAYMENT_REQUIRED, "subscription_required");
        }
    }
    next.run(req).await
}
