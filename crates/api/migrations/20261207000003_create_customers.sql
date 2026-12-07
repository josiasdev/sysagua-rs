CREATE TABLE IF NOT EXISTS customers (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    phone VARCHAR(20),
    cnpj VARCHAR(20),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    street VARCHAR(50),
    number VARCHAR(20),
    neighborhood VARCHAR(50),
    city VARCHAR(50),
    state VARCHAR(20),
    created_at DATE NOT NULL DEFAULT CURRENT_DATE
);

CREATE INDEX IF NOT EXISTS idx_customers_name ON customers(name);
