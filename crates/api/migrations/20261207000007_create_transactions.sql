CREATE TABLE IF NOT EXISTS transactions (
    id BIGSERIAL PRIMARY KEY,
    amount NUMERIC(12,2) NOT NULL,
    type VARCHAR(20) NOT NULL,
    payment_method VARCHAR(20),
    description TEXT NOT NULL,
    responsible_user_id UUID REFERENCES users(id),
    order_id BIGINT REFERENCES orders(id),
    purchase_id BIGINT REFERENCES purchases(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_transactions_order_id ON transactions(order_id);
CREATE INDEX IF NOT EXISTS idx_transactions_purchase_id ON transactions(purchase_id);
