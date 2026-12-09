CREATE UNIQUE INDEX IF NOT EXISTS uq_payment_intents_reference
    ON payment_intents(reference);

CREATE INDEX IF NOT EXISTS idx_onchain_settlements_intent_id
    ON onchain_settlements(intent_id);
