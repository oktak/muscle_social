use actix_web::{web, HttpResponse, Responder};
use serde_json::json;

use crate::config::Config;
use crate::db;

pub fn mount(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health));
}

/// Used by humans, by the Render health check and by the Vite proxy smoke test.
async fn health(pool: web::Data<sqlx::AnyPool>, app: web::Data<Config>) -> impl Responder {
    // Data<T> derefs to Arc<T>, so two stars are needed to reach the pool itself.
    let db_ok = sqlx::query("SELECT 1").fetch_one(&**pool).await.is_ok();

    let body = json!({
        "status": if db_ok { "ok" } else { "database unreachable" },
        "db": db::driver_name(&app.database_url),
        "version": env!("CARGO_PKG_VERSION"),
        "ai": app.deepseek_api_key.is_some(),
    });

    if db_ok {
        HttpResponse::Ok().json(body)
    } else {
        HttpResponse::ServiceUnavailable().json(body)
    }
}
