pub mod auth;
pub mod billing;
pub mod customers;
pub mod dashboard;
pub mod delivery_persons;
pub mod orders;
pub mod payments;
pub mod products;
pub mod purchases;
pub mod stock;
pub mod suppliers;
pub mod transactions;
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
        .route("/api/auth/signup", post(auth::signup))
        .route("/api/auth/login", post(auth::login))
        .route("/api/users/me", get(users::me))
        .route("/api/users", get(users::list))
        .route("/api/dashboard/summary", get(dashboard::summary))
        .route("/api/products", get(products::list).post(products::create))
        .route(
            "/api/products/{id}",
            get(products::get_by_id)
                .put(products::update)
                .delete(products::deactivate),
        )
        .route(
            "/api/customers",
            get(customers::list).post(customers::create),
        )
        .route(
            "/api/customers/{id}",
            get(customers::get_by_id)
                .put(customers::update)
                .delete(customers::deactivate),
        )
        .route(
            "/api/suppliers",
            get(suppliers::list).post(suppliers::create),
        )
        .route(
            "/api/suppliers/{id}",
            get(suppliers::get_by_id)
                .put(suppliers::update)
                .delete(suppliers::deactivate),
        )
        .route(
            "/api/delivery-persons",
            get(delivery_persons::list).post(delivery_persons::create),
        )
        .route(
            "/api/delivery-persons/{id}",
            get(delivery_persons::get_by_id)
                .put(delivery_persons::update)
                .delete(delivery_persons::deactivate),
        )
        .route("/api/stock", get(stock::list).post(stock::create))
        .route("/api/stock/movements", post(stock::add_movement))
        .route("/api/stock/{id}", get(stock::get_by_id))
        .route("/api/stock/{id}/history", get(stock::list_history))
        .route(
            "/api/purchases",
            get(purchases::list).post(purchases::create),
        )
        .route(
            "/api/purchases/{id}",
            get(purchases::get_by_id).put(purchases::update),
        )
        .route("/api/orders", get(orders::list).post(orders::create))
        .route(
            "/api/orders/{id}",
            get(orders::get_by_id).put(orders::update),
        )
        .route(
            "/api/transactions",
            get(transactions::list).post(transactions::create),
        )
        .route("/api/cashier", get(transactions::cashier))
        .route("/api/billing/plans", get(billing::list_plans))
        .route("/api/billing/subscription", get(billing::my_subscription))
        .route("/api/billing/checkout", post(billing::checkout))
        .route("/api/billing/webhook", post(billing::webhook))
        .route("/api/payments/quote", get(payments::quote))
        .route("/api/payments/reconcile", post(payments::reconcile))
        .route(
            "/api/payments/pix/charge",
            post(payments::create_pix_charge),
        )
        .route(
            "/api/payments/pix/confirm",
            post(payments::confirm_pix_charge),
        )
        .route(
            "/api/payments/intents",
            get(payments::list_intents).post(payments::create_intent),
        )
        .route("/api/payments/intents/{id}", get(payments::get_intent))
        .route(
            "/api/payments/intents/{id}/confirm",
            post(payments::confirm_intent),
        )
}
