CREATE TABLE IF NOT EXISTS companies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(120) NOT NULL,
    phone VARCHAR(20),
    document VARCHAR(20),
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE users ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
CREATE INDEX IF NOT EXISTS idx_users_company_id ON users(company_id);

DO $$
DECLARE
    cid UUID;
BEGIN
    IF EXISTS (SELECT 1 FROM users WHERE company_id IS NULL) THEN
        INSERT INTO companies (name, status) VALUES ('SysAgua', 'ACTIVE') RETURNING id INTO cid;
        UPDATE users SET company_id = cid WHERE company_id IS NULL;
    END IF;
END $$;
