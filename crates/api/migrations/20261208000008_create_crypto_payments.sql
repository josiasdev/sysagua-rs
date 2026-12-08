CREATE TABLE IF NOT EXISTS crypto_wallets (
    id BIGSERIAL PRIMARY KEY,
    network VARCHAR(20) NOT NULL,
    asset VARCHAR(20) NOT NULL,
    address TEXT NOT NULL,
    label TEXT,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (network, asset, address)
);

CREATE TABLE IF NOT EXISTS payment_intents (
    id UUID PRIMARY KEY,
    order_id BIGINT REFERENCES orders(id),
    network VARCHAR(20) NOT NULL,
    asset VARCHAR(20) NOT NULL,
    amount NUMERIC(20,8) NOT NULL,
    destination_address TEXT NOT NULL,
    reference TEXT NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    tx_hash TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS onchain_settlements (
    id BIGSERIAL PRIMARY KEY,
    intent_id UUID NOT NULL REFERENCES payment_intents(id),
    network VARCHAR(20) NOT NULL,
    tx_hash TEXT NOT NULL,
    confirmed BOOLEAN NOT NULL DEFAULT FALSE,
    raw_status TEXT,
    confirmed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (network, tx_hash)
);

CREATE INDEX IF NOT EXISTS idx_payment_intents_order_id ON payment_intents(order_id);
CREATE INDEX IF NOT EXISTS idx_payment_intents_status ON payment_intents(status);
