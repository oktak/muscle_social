use serde_json::json;

pub mod config;
pub mod db;
pub mod error;
pub mod routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let cfg = config::Config::from_env();
    let pool = db::connect(&cfg.database_url)
        .await
        .expect("could not connect to the database");

    db::run_migrations(&pool).await.expect("migrations failed");

    // Dev CORS: http://localhost:5173 (Vite). Production origin comes from FRONTEND_ORIGINS.
    let origins = cfg.frontend_origins.clone();
    let port = cfg.port;

    tracing::info!("listening on 0.0.0.0:{}", cfg.port);

    actix_web::HttpServer::new(move || {
        // Cors is not Clone, so a fresh one is built for every worker.
        let mut cors = actix_cors::Cors::default();
        for origin in &origins {
            cors = cors.allowed_origin(origin);
        }
        let cors = cors
            .allowed_methods(["GET", "POST", "DELETE", "OPTIONS"])
            .allowed_headers([actix_web::http::header::CONTENT_TYPE, actix_web::http::header::COOKIE])
            .supports_credentials()
            .max_age(3600);

        actix_web::App::new()
            .wrap(cors)
            .app_data(actix_web::web::Data::new(pool.clone()))
            .app_data(actix_web::web::Data::new(cfg.clone()))
            .app_data(actix_web::web::JsonConfig::default().limit(64 * 1024))
            .configure(routes::mount)
            .default_service(actix_web::web::route().to(|| async {
                actix_web::HttpResponse::NotFound().json(json!({ "error": "not found" }))
            }))
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
    .map_err(|e| {
        tracing::error!("server error: {e}");
        std::io::Error::other(e.to_string())
    })
}
