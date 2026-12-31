use actix_web::ResponseError;
use muscle_api::{auth::RateLimiter, config, cors, db, error::AppError, routes};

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
    let limiter = actix_web::web::Data::new(RateLimiter::default());

    tracing::info!("listening on 0.0.0.0:{}", cfg.port);

    actix_web::HttpServer::new(move || {
        actix_web::App::new()
            .wrap(cors::build(&origins))
            .app_data(actix_web::web::Data::new(pool.clone()))
            .app_data(actix_web::web::Data::new(cfg.clone()))
            .app_data(limiter.clone())
            .app_data(actix_web::web::JsonConfig::default().limit(64 * 1024))
            .configure(routes::mount)
            .default_service(actix_web::web::route().to(|| async {
                AppError::NotFound("not found".into()).error_response()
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
