use axum::{Json, extract::State};
use bigdecimal::BigDecimal;
use serde::Serialize;
use sqlx::FromRow;

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::ApiResult,
    state::AppState,
};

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
    auth: AuthUser,
) -> ApiResult<Json<DashboardSummary>> {
    let company_id = tenant::tenant_id(&auth)?;
    let summary = sqlx::query_as::<_, DashboardSummary>(
        r#"
        SELECT
            (SELECT count(*) FROM customers WHERE active AND company_id = $1) AS active_customers,
            (SELECT count(*) FROM products WHERE active AND company_id = $1) AS active_products,
            (SELECT count(*) FROM orders WHERE delivery_status = 'PENDING' AND company_id = $1) AS pending_orders,
            (SELECT count(*) FROM orders WHERE delivery_status = 'FINISHED' AND company_id = $1) AS finished_orders,
            (SELECT count(*) FROM stock
                WHERE company_id = $1 AND initial_quantity + total_entries - total_withdrawals <= 10) AS low_stock,
            (SELECT COALESCE(SUM(CASE WHEN type = 'INCOME' THEN amount ELSE -amount END), 0)
                FROM transactions WHERE company_id = $1) AS cash_balance,
            (SELECT COALESCE(SUM(total), 0) FROM orders
                WHERE company_id = $1
                  AND date_trunc('month', created_at) = date_trunc('month', now())
                  AND delivery_status <> 'CANCELED') AS month_revenue,
            (SELECT COALESCE(SUM(balance), 0) FROM orders
                WHERE company_id = $1
                  AND COALESCE(balance, 0) > 0
                  AND delivery_status <> 'CANCELED') AS receivables,
            (SELECT COALESCE(SUM(total), 0) FROM purchases
                WHERE company_id = $1
                  AND date_trunc('month', created_at) = date_trunc('month', now())
                  AND active) AS month_purchases
        "#,
    )
    .bind(company_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(summary))
}
