use sqlx::any::AnyPoolOptions;
use sqlx::AnyPool;

/// One pool type for both drivers: `sqlite:…` locally, `postgres:…` on Supabase.
pub async fn connect(url: &str) -> Result<AnyPool, sqlx::Error> {
    sqlx::any::install_default_drivers();

    if let Some(path) = sqlite_path(url) {
        if let Some(parent) = std::path::Path::new(&path).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
    }

    AnyPoolOptions::new()
        .max_connections(5)
        .connect(url)
        .await
}

/// `sqlite:data/app.db?mode=rwc` -> `data/app.db` (so we can create the folder).
fn sqlite_path(url: &str) -> Option<String> {
    let rest = url.strip_prefix("sqlite:")?;
    let rest = rest.trim_start_matches("//");
    if rest.starts_with("memory:") || rest.is_empty() {
        return None;
    }
    Some(rest.split('?').next().unwrap_or(rest).to_string())
}

/// Migrations are compiled into the binary (`migrations/*.sql`), so the deployed
/// service does not need the folder on disk.
pub async fn run_migrations(pool: &AnyPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Which driver the URL points at — shown by /api/health.
pub fn driver_name(url: &str) -> &'static str {
    if url.starts_with("postgres") {
        "postgresql"
    } else {
        "sqlite"
    }
}
