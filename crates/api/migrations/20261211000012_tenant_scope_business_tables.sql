ALTER TABLE product_categories ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE product_lines ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE products ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE customers ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE suppliers ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE delivery_persons ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE stock ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE stock_history ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE purchases ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE product_purchases ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE orders ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE product_orders ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE transactions ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE crypto_wallets ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE payment_intents ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);
ALTER TABLE onchain_settlements ADD COLUMN IF NOT EXISTS company_id UUID REFERENCES companies(id);

CREATE INDEX IF NOT EXISTS idx_products_company_id ON products(company_id);
CREATE INDEX IF NOT EXISTS idx_customers_company_id ON customers(company_id);
CREATE INDEX IF NOT EXISTS idx_suppliers_company_id ON suppliers(company_id);
CREATE INDEX IF NOT EXISTS idx_delivery_persons_company_id ON delivery_persons(company_id);
CREATE INDEX IF NOT EXISTS idx_stock_company_id ON stock(company_id);
CREATE INDEX IF NOT EXISTS idx_purchases_company_id ON purchases(company_id);
CREATE INDEX IF NOT EXISTS idx_orders_company_id ON orders(company_id);
CREATE INDEX IF NOT EXISTS idx_transactions_company_id ON transactions(company_id);
CREATE INDEX IF NOT EXISTS idx_payment_intents_company_id ON payment_intents(company_id);

DO $$
DECLARE
    cid UUID;
BEGIN
    SELECT id INTO cid FROM companies ORDER BY created_at LIMIT 1;
    IF cid IS NULL THEN
        INSERT INTO companies (name, status) VALUES ('SysAgua', 'ACTIVE') RETURNING id INTO cid;
    END IF;

    UPDATE product_categories SET company_id = cid WHERE company_id IS NULL;
    UPDATE product_lines SET company_id = cid WHERE company_id IS NULL;
    UPDATE products SET company_id = cid WHERE company_id IS NULL;
    UPDATE customers SET company_id = cid WHERE company_id IS NULL;
    UPDATE suppliers SET company_id = cid WHERE company_id IS NULL;
    UPDATE delivery_persons SET company_id = cid WHERE company_id IS NULL;
    UPDATE stock SET company_id = cid WHERE company_id IS NULL;
    UPDATE purchases SET company_id = cid WHERE company_id IS NULL;
    UPDATE orders SET company_id = cid WHERE company_id IS NULL;
    UPDATE transactions SET company_id = cid WHERE company_id IS NULL;
    UPDATE crypto_wallets SET company_id = cid WHERE company_id IS NULL;
    UPDATE payment_intents SET company_id = cid WHERE company_id IS NULL;

    UPDATE stock_history sh SET company_id = s.company_id FROM stock s WHERE sh.stock_id = s.id AND sh.company_id IS NULL;
    UPDATE product_purchases pp SET company_id = p.company_id FROM purchases p WHERE pp.purchase_id = p.id AND pp.company_id IS NULL;
    UPDATE product_orders po SET company_id = o.company_id FROM orders o WHERE po.order_id = o.id AND po.company_id IS NULL;
    UPDATE onchain_settlements os SET company_id = pi.company_id FROM payment_intents pi WHERE os.intent_id = pi.id AND os.company_id IS NULL;

    -- fallback for any orphan rows
    UPDATE stock_history SET company_id = cid WHERE company_id IS NULL;
    UPDATE product_purchases SET company_id = cid WHERE company_id IS NULL;
    UPDATE product_orders SET company_id = cid WHERE company_id IS NULL;
    UPDATE onchain_settlements SET company_id = cid WHERE company_id IS NULL;
END $$;
