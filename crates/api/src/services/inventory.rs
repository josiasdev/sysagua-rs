use bigdecimal::BigDecimal;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};

pub async fn add_stock(
    tx: &mut Transaction<'_, Postgres>,
    product_id: i64,
    quantity: i32,
    user_id: Option<Uuid>,
    description: &str,
) -> ApiResult<()> {
    if quantity <= 0 {
        return Err(ApiError::BadRequest("quantity must be > 0".into()));
    }

    sqlx::query(
        "INSERT INTO stock (product_id, initial_quantity) VALUES ($1, 0)
         ON CONFLICT (product_id) DO NOTHING",
    )
    .bind(product_id)
    .execute(&mut **tx)
    .await?;

    let stock_id: i64 = sqlx::query_scalar(
        "UPDATE stock SET total_entries = total_entries + $1, updated_at = now()
         WHERE product_id = $2
         RETURNING id",
    )
    .bind(quantity)
    .bind(product_id)
    .fetch_one(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO stock_history (stock_id, responsible_user_id, type, quantity, description)
         VALUES ($1,$2,'ENTRY',$3,$4)",
    )
    .bind(stock_id)
    .bind(user_id)
    .bind(quantity)
    .bind(description)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn withdraw_stock(
    tx: &mut Transaction<'_, Postgres>,
    product_id: i64,
    quantity: i32,
    user_id: Option<Uuid>,
    description: &str,
) -> ApiResult<()> {
    if quantity <= 0 {
        return Err(ApiError::BadRequest("quantity must be > 0".into()));
    }

    let row: Option<(i64, i32, i32, i32)> = sqlx::query_as(
        "SELECT id, initial_quantity, total_entries, total_withdrawals
         FROM stock WHERE product_id = $1 FOR UPDATE",
    )
    .bind(product_id)
    .fetch_optional(&mut **tx)
    .await?;

    let Some((stock_id, initial, entries, withdrawals)) = row else {
        return Err(ApiError::BadRequest(format!(
            "no stock registered for product {product_id}"
        )));
    };

    let current = initial + entries - withdrawals;
    if current < quantity {
        return Err(ApiError::BadRequest(format!(
            "insufficient stock for product {product_id}"
        )));
    }

    sqlx::query(
        "UPDATE stock SET total_withdrawals = total_withdrawals + $1, updated_at = now()
         WHERE id = $2",
    )
    .bind(quantity)
    .bind(stock_id)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO stock_history (stock_id, responsible_user_id, type, quantity, description)
         VALUES ($1,$2,'WITHDRAWAL',$3,$4)",
    )
    .bind(stock_id)
    .bind(user_id)
    .bind(quantity)
    .bind(description)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub struct CashEntry<'a> {
    pub amount: &'a BigDecimal,
    pub kind: &'a str,
    pub payment_method: Option<&'a str>,
    pub description: &'a str,
    pub user_id: Option<Uuid>,
    pub order_id: Option<i64>,
    pub purchase_id: Option<i64>,
}

pub async fn register_cash(
    tx: &mut Transaction<'_, Postgres>,
    entry: CashEntry<'_>,
) -> ApiResult<()> {
    if entry.amount <= &BigDecimal::from(0) {
        return Ok(());
    }

    sqlx::query(
        "INSERT INTO transactions
             (amount, type, payment_method, description, responsible_user_id, order_id, purchase_id)
         VALUES ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(entry.amount)
    .bind(entry.kind)
    .bind(entry.payment_method)
    .bind(entry.description)
    .bind(entry.user_id)
    .bind(entry.order_id)
    .bind(entry.purchase_id)
    .execute(&mut **tx)
    .await?;

    Ok(())
}
