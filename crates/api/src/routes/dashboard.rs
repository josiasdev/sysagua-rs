use axum::{Json, extract::State};
use bigdecimal::BigDecimal;
use serde::Serialize;
use sqlx::FromRow;

use crate::{auth::jwt::AuthUser, error::ApiResult, state::AppState};

#[derive(Debug, Serialize, FromRow)]
pub struct DashboardSummary {
    pub active_customers: i64,
    pub active_products: i64,
    pub pending_orders: i64,
    pub finished_orders: i64,
    pub low_stock: i64,
    pub cash_balance: BigDecimal,
    pub month_revenue: BigDecimal,
    pub receivables: BigDecimal,
    pub month_purchases: BigDecimal,
}

pub async fn summary(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> ApiResult<Json<DashboardSummary>> {
    let summary = sqlx::query_as::<_, DashboardSummary>(
        r#"
        SELECT
            (SELECT count(*) FROM customers WHERE active) AS active_customers,
            (SELECT count(*) FROM products WHERE active) AS active_products,
            (SELECT count(*) FROM orders WHERE delivery_status = 'PENDING') AS pending_orders,
            (SELECT count(*) FROM orders WHERE delivery_status = 'FINISHED') AS finished_orders,
            (SELECT count(*) FROM stock
                WHERE initial_quantity + total_entries - total_withdrawals <= 10) AS low_stock,
            (SELECT COALESCE(SUM(CASE WHEN type = 'INCOME' THEN amount ELSE -amount END), 0)
                FROM transactions) AS cash_balance,
            (SELECT COALESCE(SUM(total), 0) FROM orders
                WHERE date_trunc('month', created_at) = date_trunc('month', now())
                  AND delivery_status <> 'CANCELED') AS month_revenue,
            (SELECT COALESCE(SUM(balance), 0) FROM orders
                WHERE COALESCE(balance, 0) > 0
                  AND delivery_status <> 'CANCELED') AS receivables,
            (SELECT COALESCE(SUM(total), 0) FROM purchases
                WHERE date_trunc('month', created_at) = date_trunc('month', now())
                  AND active) AS month_purchases
        "#,
    )
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(summary))
}
