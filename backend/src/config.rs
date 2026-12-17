/// Everything read from the environment. Never commit real values — `.env` is git-ignored.
#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub frontend_origins: Vec<String>,
    pub port: u16,
    pub session_secret: String,
    pub cookie_secure: bool,
    pub deepseek_api_key: Option<String>,
    pub deepseek_api_url: String,
    pub deepseek_model: String,
}

impl Config {
    pub fn from_env() -> Self {
        let database_url =
            std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:data/app.db?mode=rwc".into());

        let frontend_origins = std::env::var("FRONTEND_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".into())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let port = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080);

        let session_secret =
            std::env::var("SESSION_SECRET").unwrap_or_else(|_| "dev-only-secret-change-me".into());

        let cookie_secure = std::env::var("COOKIE_SECURE")
            .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        let deepseek_api_key = std::env::var("DEEPSEEK_API_KEY").ok().filter(|s| !s.is_empty());
        let deepseek_api_url = std::env::var("DEEPSEEK_API_URL")
            .unwrap_or_else(|_| "https://api.deepseek.com/chat/completions".into());
        let deepseek_model =
            std::env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-chat".into());

        Self {
            database_url,
            frontend_origins,
            port,
            session_secret,
            cookie_secure,
            deepseek_api_key,
            deepseek_api_url,
            deepseek_model,
        }
    }
}
