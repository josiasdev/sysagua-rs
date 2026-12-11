use axum::{
    Json,
    extract::{Path, Query, State},
};
use bigdecimal::BigDecimal;
use std::str::FromStr;

use crate::{
    auth::{jwt::AuthUser, tenant},
    error::{ApiError, ApiResult},
    models::order::{CreateOrderRequest, Order, OrderView, ProductOrder},
    pagination::Pagination,
    services::inventory,
    state::AppState,
};

fn zero() -> BigDecimal {
    BigDecimal::from_str("0").unwrap()
}

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(pagination): Query<Pagination>,
) -> ApiResult<Json<Vec<Order>>> {
    let company_id = tenant::tenant_id(&auth)?;
    let (limit, offset) = pagination.limit_offset();
    let items = sqlx::query_as::<_, Order>(
        "SELECT id, company_id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at, stock_processed_at FROM orders WHERE company_id = $1 ORDER BY id DESC LIMIT $2 OFFSET $3"
    ).bind(company_id).bind(limit).bind(offset).fetch_all(&state.pool).await?;
    Ok(Json(items))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<OrderView>> {
    let company_id = tenant::tenant_id(&auth)?;
    let order = sqlx::query_as::<_, Order>(
        "SELECT id, company_id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at, stock_processed_at FROM orders WHERE id = $1 AND company_id = $2"
    ).bind(id).bind(company_id).fetch_optional(&state.pool).await?.ok_or(ApiError::NotFound)?;
    let items = sqlx::query_as::<_, ProductOrder>(
        "SELECT id, company_id, order_id, product_id, quantity, unit_price, total FROM product_orders WHERE order_id = $1 AND company_id = $2 ORDER BY id"
    ).bind(id).bind(company_id).fetch_all(&state.pool).await?;
    Ok(Json(OrderView { order, items }))
}

pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(p): Json<CreateOrderRequest>,
) -> ApiResult<Json<OrderView>> {
    let company_id = tenant::tenant_id(&auth)?;
    let claims = auth.0.clone();
    if p.items.is_empty() {
        return Err(ApiError::BadRequest("items are required".into()));
    }
    let mut total = zero();
    for it in &p.items {
        if it.quantity <= 0 {
            return Err(ApiError::BadRequest("quantity must be > 0".into()));
        }
        total += it.unit_price.clone() * BigDecimal::from(it.quantity);
    }
    let mut paid = p.paid_amount.clone().unwrap_or_else(zero);
    if p.payment_status.as_deref() == Some("PAID") && p.paid_amount.is_none() {
        paid = total.clone();
    }
    let balance = total.clone() - paid.clone();

    let mut tx = state.pool.begin().await?;
    let order = sqlx::query_as::<_, Order>(
        r#"INSERT INTO orders (company_id, customer_id, delivery_person_id, total, paid_amount, balance, payment_method, payment_status, description)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
           RETURNING id, company_id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at, stock_processed_at"#
    )
    .bind(company_id)
    .bind(p.customer_id).bind(p.delivery_person_id).bind(&total).bind(&paid).bind(&balance)
    .bind(&p.payment_method).bind(&p.payment_status).bind(&p.description)
    .fetch_one(&mut *tx).await?;

    let mut items = Vec::new();
    for it in &p.items {
        let item_total = it.unit_price.clone() * BigDecimal::from(it.quantity);
        let row = sqlx::query_as::<_, ProductOrder>(
            r#"INSERT INTO product_orders (company_id, order_id, product_id, quantity, unit_price, total)
               VALUES ($1,$2,$3,$4,$5,$6)
               RETURNING id, company_id, order_id, product_id, quantity, unit_price, total"#,
        )
        .bind(company_id)
        .bind(order.id)
        .bind(it.product_id)
        .bind(it.quantity)
        .bind(&it.unit_price)
        .bind(&item_total)
        .fetch_one(&mut *tx)
        .await?;
        items.push(row);
    }

    inventory::register_cash(
        &mut tx,
        inventory::CashEntry {
            amount: &paid,
            kind: "INCOME",
            payment_method: p.payment_method.as_deref(),
            description: &format!("Pedido #{}", order.id),
            user_id: Some(claims.sub),
            order_id: Some(order.id),
            purchase_id: None,
        },
    )
    .await?;

    tx.commit().await?;
    Ok(Json(OrderView { order, items }))
}

pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(p): Json<crate::models::order::UpdateOrderRequest>,
) -> ApiResult<Json<Order>> {
    let company_id = tenant::tenant_id(&auth)?;
    let claims = auth.0.clone();
    if let Some(status) = &p.delivery_status
        && !matches!(status.as_str(), "PENDING" | "FINISHED" | "CANCELED")
    {
        return Err(ApiError::BadRequest("invalid delivery_status".into()));
    }
    if let Some(status) = &p.payment_status
        && !matches!(status.as_str(), "PAID" | "PENDING" | "CANCELED")
    {
        return Err(ApiError::BadRequest("invalid payment_status".into()));
    }

    let mut tx = state.pool.begin().await?;
    let current = sqlx::query_as::<_, Order>(
        "SELECT id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at, stock_processed_at FROM orders WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    let total = current.total.clone().unwrap_or_else(zero);
    let previous_paid = current.paid_amount.clone().unwrap_or_else(zero);
    let mut paid = p
        .paid_amount
        .clone()
        .or(current.paid_amount.clone())
        .unwrap_or_else(zero);
    if p.payment_status.as_deref() == Some("PAID") && p.paid_amount.is_none() {
        paid = total.clone();
    }
    let balance = total - paid.clone();
    let payment_method = p.payment_method.clone().or(current.payment_method.clone());

    let finishing = p.delivery_status.as_deref() == Some("FINISHED");
    let canceling = p.delivery_status.as_deref() == Some("CANCELED");
    let should_deduct = finishing && current.stock_processed_at.is_none();
    let should_restore = canceling && current.stock_processed_at.is_some();

    let items = sqlx::query_as::<_, ProductOrder>(
        "SELECT id, company_id, order_id, product_id, quantity, unit_price, total FROM product_orders WHERE order_id = $1 AND company_id = $2 ORDER BY id",
    )
    .bind(id)
    .bind(company_id)
    .fetch_all(&mut *tx)
    .await?;

    if should_deduct {
        for it in &items {
            inventory::withdraw_stock(
                &mut tx,
                it.product_id,
                it.quantity,
                Some(claims.sub),
                &format!("Pedido #{id}"),
            )
            .await?;
        }
    }

    if should_restore {
        for it in &items {
            inventory::add_stock(
                &mut tx,
                it.product_id,
                it.quantity,
                Some(claims.sub),
                &format!("Pedido #{id} (cancelamento)"),
            )
            .await?;
        }
    }

    let stock_processed_at = if finishing {
        Some(chrono::Utc::now())
    } else if canceling {
        None
    } else {
        current.stock_processed_at
    };

    let item = sqlx::query_as::<_, Order>(
        r#"UPDATE orders SET
             delivery_status = COALESCE($1, delivery_status),
             payment_status = COALESCE($2, payment_status),
             payment_method = COALESCE($3, payment_method),
             paid_amount = $4,
             balance = $5,
             description = COALESCE($6, description),
             finished_at = CASE WHEN COALESCE($1, delivery_status) = 'FINISHED' THEN now() ELSE finished_at END,
             canceled_at = CASE WHEN COALESCE($1, delivery_status) = 'CANCELED' THEN now() ELSE canceled_at END,
             stock_processed_at = $7
           WHERE id = $8 AND company_id = $9
           RETURNING id, company_id, customer_id, delivery_person_id, delivery_status, total, paid_amount, balance, payment_method, payment_status, description, created_at, finished_at, canceled_at, stock_processed_at"#,
    )
    .bind(&p.delivery_status)
    .bind(&p.payment_status)
    .bind(&payment_method)
    .bind(&paid)
    .bind(&balance)
    .bind(&p.description)
    .bind(stock_processed_at)
    .bind(id)
    .bind(company_id)
    .fetch_one(&mut *tx)
    .await?;

    let delta = paid - previous_paid;
    inventory::register_cash(
        &mut tx,
        inventory::CashEntry {
            amount: &delta,
            kind: "INCOME",
            payment_method: payment_method.as_deref(),
            description: &format!("Pedido #{id}"),
            user_id: Some(claims.sub),
            order_id: Some(id),
            purchase_id: None,
        },
    )
    .await?;

    tx.commit().await?;
    Ok(Json(item))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        auth::jwt::Claims, config::AppConfig, models::order::OrderItemInput, state::AppState,
    };

    fn test_config() -> AppConfig {
        AppConfig {
            database_url: String::new(),
            jwt_secret: "test-secret".into(),
            port: 0,
            cors_allowed_origins: Vec::new(),
            first_owner_email: None,
            first_owner_password: None,
            billing_provider: "mock".into(),
            billing_webhook_token: None,
        }
    }

    #[tokio::test]
    async fn finishing_order_deducts_stock_and_records_income() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            return;
        };
        let pool = sqlx::PgPool::connect(&url).await.expect("database");
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        let suffix = uuid::Uuid::new_v4();
        let company_id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO companies (name, status) VALUES ($1, 'ACTIVE') RETURNING id",
        )
        .bind(format!("Test Co {suffix}"))
        .fetch_one(&pool)
        .await
        .expect("company");

        let user_id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO users (company_id, name, email, password_hash, status, access)
             VALUES ($1, 'Test', $2, 'hash', 'ACTIVE', 'OWNER') RETURNING id",
        )
        .bind(company_id)
        .bind(format!("test-{suffix}@example.test"))
        .fetch_one(&pool)
        .await
        .expect("user");

        let product_id: i64 = sqlx::query_scalar(
            "INSERT INTO products (company_id, name, unit) VALUES ($1, $2, 'UN') RETURNING id",
        )
        .bind(company_id)
        .bind(format!("product-{suffix}"))
        .fetch_one(&pool)
        .await
        .expect("product");

        sqlx::query(
            "INSERT INTO stock (company_id, product_id, initial_quantity) VALUES ($1, $2, 10)",
        )
        .bind(company_id)
        .bind(product_id)
        .execute(&pool)
        .await
        .expect("stock");

        let state = AppState {
            pool: pool.clone(),
            config: test_config(),
        };
        let claims = Claims {
            sub: user_id,
            email: format!("test-{suffix}@example.test"),
            access: "OWNER".into(),
            company_id: Some(company_id),
            exp: usize::MAX,
        };

        let created = create(
            State(state.clone()),
            AuthUser(claims.clone()),
            Json(CreateOrderRequest {
                customer_id: None,
                delivery_person_id: None,
                description: Some("integration test".into()),
                payment_method: Some("PIX".into()),
                payment_status: Some("PAID".into()),
                paid_amount: None,
                items: vec![OrderItemInput {
                    product_id,
                    quantity: 3,
                    unit_price: BigDecimal::from_str("10.00").unwrap(),
                }],
            }),
        )
        .await
        .expect("create order");

        let order_id = created.0.order.id;

        let updated = update(
            State(state.clone()),
            AuthUser(claims),
            Path(order_id),
            Json(crate::models::order::UpdateOrderRequest {
                delivery_status: Some("FINISHED".into()),
                payment_status: None,
                payment_method: None,
                paid_amount: None,
                description: None,
            }),
        )
        .await
        .expect("finish order");

        assert!(updated.0.stock_processed_at.is_some());

        let (initial, entries, withdrawals): (i32, i32, i32) = sqlx::query_as(
            "SELECT initial_quantity, total_entries, total_withdrawals FROM stock WHERE product_id = $1",
        )
        .bind(product_id)
        .fetch_one(&pool)
        .await
        .expect("stock row");
        assert_eq!(initial + entries - withdrawals, 7);

        let income: BigDecimal = sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount), 0) FROM transactions WHERE order_id = $1 AND type = 'INCOME'",
        )
        .bind(order_id)
        .fetch_one(&pool)
        .await
        .expect("income");
        assert_eq!(income, BigDecimal::from_str("30.00").unwrap());
    }
}
