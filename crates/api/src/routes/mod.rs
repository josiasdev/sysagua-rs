pub mod auth;
pub mod customers;
pub mod products;
pub mod users;

use axum::{
    Router,
    routing::{get, post},
};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(super::health))
        .route("/", get(super::health))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/users/me", get(users::me))
        .route("/api/users", get(users::list))
        .route("/api/products", get(products::list).post(products::create))
        .route("/api/products/{id}", get(products::get_by_id))
        .route(
            "/api/customers",
            get(customers::list).post(customers::create),
        )
        .route("/api/customers/{id}", get(customers::get_by_id))
}
