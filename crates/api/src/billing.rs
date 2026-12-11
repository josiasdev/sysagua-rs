use serde::{Deserialize, Serialize};

#[derive(Clone)]
#[allow(dead_code)]
pub struct BillingConfig {
    pub provider: String,
    pub _asaas_api_url: Option<String>,
    pub _asaas_api_key: Option<String>,
    pub webhook_token: Option<String>,
}

impl BillingConfig {
    #[allow(dead_code)]
    pub fn from_env() -> Self {
        Self {
            provider: std::env::var("BILLING_PROVIDER").unwrap_or_else(|_| "mock".into()),
            _asaas_api_url: std::env::var("ASAAS_API_URL").ok(),
            _asaas_api_key: std::env::var("ASAAS_API_KEY").ok(),
            webhook_token: std::env::var("BILLING_WEBHOOK_TOKEN").ok(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CheckoutResult {
    pub provider_charge_id: String,
    pub checkout_url: String,
}

pub fn create_checkout(
    config: &BillingConfig,
    company_name: &str,
    plan_name: &str,
    amount_cents: i32,
    method: &str,
) -> CheckoutResult {
    // Default/mock provider: generates a local checkout reference.
    // Real provider (Asaas) can be wired here using ASAAS_API_URL/ASAAS_API_KEY.
    let _ = (config, company_name, plan_name, amount_cents, method);
    let id = uuid::Uuid::new_v4().to_string();
    CheckoutResult {
        provider_charge_id: id.clone(),
        checkout_url: format!("/billing/checkout/mock/{}", id),
    }
}

pub fn webhook_authorized(config: &BillingConfig, token: Option<&str>) -> bool {
    match (&config.webhook_token, token) {
        (Some(expected), Some(got)) => expected == got,
        (None, _) => config.provider == "mock", // mock allows local dev
        _ => false,
    }
}
