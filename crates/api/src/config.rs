#[derive(Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub cors_allowed_origins: Vec<String>,
    pub first_owner_email: Option<String>,
    pub first_owner_password: Option<String>,
    pub billing_provider: String,
    pub billing_webhook_token: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is required");
        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET is required");
        let port = std::env::var("PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);
        let cors_allowed_origins = std::env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:4205".into())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let first_owner_email = std::env::var("FIRST_OWNER_EMAIL").ok();
        let first_owner_password = std::env::var("FIRST_OWNER_PASSWORD").ok();
        let billing_provider = std::env::var("BILLING_PROVIDER").unwrap_or_else(|_| "mock".into());
        let billing_webhook_token = std::env::var("BILLING_WEBHOOK_TOKEN").ok();
        Self {
            database_url,
            jwt_secret,
            port,
            cors_allowed_origins,
            first_owner_email,
            first_owner_password,
            billing_provider,
            billing_webhook_token,
        }
    }
}
