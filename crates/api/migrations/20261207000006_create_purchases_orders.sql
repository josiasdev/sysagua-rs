CREATE TABLE IF NOT EXISTS purchases (
    id BIGSERIAL PRIMARY KEY,
    supplier_id BIGINT REFERENCES suppliers(id),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    total NUMERIC(12,2),
    paid_amount NUMERIC(12,2),
    balance NUMERIC(12,2),
    payment_method VARCHAR(20),
    payment_status VARCHAR(20),
    description TEXT,
    nfe TEXT,
    entry_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at TIMESTAMPTZ,
    canceled_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS product_purchases (
    id BIGSERIAL PRIMARY KEY,
    purchase_id BIGINT NOT NULL REFERENCES purchases(id) ON DELETE CASCADE,
    product_id BIGINT NOT NULL REFERENCES products(id),
    quantity INTEGER NOT NULL,
    unit_price NUMERIC(12,2) NOT NULL,
    total NUMERIC(12,2)
);

CREATE TABLE IF NOT EXISTS orders (
    id BIGSERIAL PRIMARY KEY,
    customer_id BIGINT REFERENCES customers(id),
    delivery_person_id BIGINT REFERENCES delivery_persons(id),
    delivery_status VARCHAR(20) NOT NULL DEFAULT 'PENDING',
    total NUMERIC(12,2),
    paid_amount NUMERIC(12,2),
    balance NUMERIC(12,2),
    payment_method VARCHAR(20),
    payment_status VARCHAR(20),
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at TIMESTAMPTZ,
    canceled_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS product_orders (
    id BIGSERIAL PRIMARY KEY,
    order_id BIGINT NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    product_id BIGINT NOT NULL REFERENCES products(id),
    quantity INTEGER NOT NULL,
    unit_price NUMERIC(12,2) NOT NULL,
    total NUMERIC(12,2)
);
