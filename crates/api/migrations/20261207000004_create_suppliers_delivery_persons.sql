CREATE TABLE IF NOT EXISTS suppliers (
    id BIGSERIAL PRIMARY KEY,
    social_reason TEXT NOT NULL,
    trade_name TEXT,
    cnpj VARCHAR(20),
    phone VARCHAR(20),
    state_registration TEXT,
    municipal_registration TEXT,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    street VARCHAR(50),
    number VARCHAR(20),
    neighborhood VARCHAR(50),
    city VARCHAR(50),
    state VARCHAR(20)
);

CREATE TABLE IF NOT EXISTS delivery_persons (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    phone VARCHAR(20),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATE NOT NULL DEFAULT CURRENT_DATE
);
