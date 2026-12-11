CREATE TABLE IF NOT EXISTS plans (
    id SERIAL PRIMARY KEY,
    code VARCHAR(30) NOT NULL UNIQUE,
    name VARCHAR(60) NOT NULL,
    price_cents INTEGER NOT NULL,
    interval_months INTEGER NOT NULL DEFAULT 1,
    active BOOLEAN NOT NULL DEFAULT TRUE
);

INSERT INTO plans (code, name, price_cents, interval_months, active)
VALUES
    ('BASIC', 'Basico', 7900, 1, TRUE),
    ('PRO', 'Pro', 14900, 1, TRUE)
ON CONFLICT (code) DO NOTHING;

CREATE TABLE IF NOT EXISTS subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    company_id UUID NOT NULL REFERENCES companies(id),
    plan_id INTEGER NOT NULL REFERENCES plans(id),
    status VARCHAR(30) NOT NULL DEFAULT 'TRIALING',
    trial_ends_at TIMESTAMPTZ,
    current_period_end TIMESTAMPTZ,
    provider VARCHAR(30),
    provider_subscription_id VARCHAR(120),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (company_id)
);

CREATE TABLE IF NOT EXISTS billing_payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    subscription_id UUID NOT NULL REFERENCES subscriptions(id),
    company_id UUID NOT NULL REFERENCES companies(id),
    method VARCHAR(30) NOT NULL,
    amount_cents INTEGER NOT NULL,
    status VARCHAR(30) NOT NULL DEFAULT 'PENDING',
    provider_charge_id VARCHAR(120),
    checkout_url TEXT,
    paid_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_subscriptions_company_id ON subscriptions(company_id);
CREATE INDEX IF NOT EXISTS idx_billing_payments_company_id ON billing_payments(company_id);
