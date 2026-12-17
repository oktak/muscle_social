use actix_web::{
    http::{Method, StatusCode},
    test, web, App, HttpResponse, ResponseError,
};
use muscle_api::{config::Config, cors, db, error::AppError, routes};
use serde_json::Value;
use sqlx::Row;

async fn test_pool() -> sqlx::AnyPool {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| sqlx::any::install_default_drivers());

    sqlx::any::AnyPoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap()
}

fn test_config() -> Config {
    Config {
        database_url: "sqlite::memory:".into(),
        frontend_origins: vec!["http://localhost:5173".into()],
        port: 8081,
        session_secret: "test-secret".into(),
        cookie_secure: false,
        deepseek_api_key: None,
        deepseek_api_url: "https://api.deepseek.com/chat/completions".into(),
        deepseek_model: "deepseek-chat".into(),
    }
}

#[actix_web::test]
async fn health_route_returns_ok_json() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(test_pool().await))
            .app_data(web::Data::new(test_config()))
            .configure(routes::mount),
    )
    .await;

    let req = test::TestRequest::get().uri("/api/health").to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), 200);

    let body: Value = test::read_body_json(res).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["db"], "sqlite");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["ai"], false);
}

#[actix_web::test]
async fn migrations_create_all_tables() {
    let pool = test_pool().await;
    db::run_migrations(&pool).await.unwrap();

    let rows = sqlx::query("SELECT name FROM sqlite_master WHERE type = 'table'")
        .fetch_all(&pool)
        .await
        .unwrap();
    let names: Vec<String> = rows.iter().map(|r| r.get::<String, _>("name")).collect();

    for table in ["users", "sessions", "social_posts", "comments", "comment_usage"] {
        assert!(names.iter().any(|n| n.as_str() == table), "missing table {table}");
    }
}

#[actix_web::test]
async fn cors_allows_vite_origin_and_credentials() {
    let app = test::init_service(
        App::new()
            .wrap(cors::build(&["http://localhost:5173".into()]))
            .route("/api/health", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let req = test::TestRequest::default()
        .method(Method::OPTIONS)
        .uri("/api/health")
        .insert_header(("Origin", "http://localhost:5173"))
        .insert_header(("Access-Control-Request-Method", "GET"))
        .to_request();
    let res = test::call_service(&app, req).await;

    assert!(res.status().is_success());
    assert_eq!(
        res.headers().get("access-control-allow-origin").unwrap(),
        "http://localhost:5173"
    );
    assert_eq!(
        res.headers().get("access-control-allow-credentials").unwrap(),
        "true"
    );
}

#[actix_web::test]
async fn cors_rejects_unknown_origin() {
    let app = test::init_service(
        App::new()
            .wrap(cors::build(&["http://localhost:5173".into()]))
            .route("/api/health", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let req = test::TestRequest::default()
        .method(Method::OPTIONS)
        .uri("/api/health")
        .insert_header(("Origin", "https://evil.example"))
        .insert_header(("Access-Control-Request-Method", "GET"))
        .to_request();
    let res = test::call_service(&app, req).await;

    assert!(res.headers().get("access-control-allow-origin").is_none());
}

#[actix_web::test]
async fn unknown_route_returns_app_error_json() {
    let app = test::init_service(
        App::new()
            .configure(routes::mount)
            .default_service(web::route().to(|| async {
                AppError::NotFound("not found".into()).error_response()
            })),
    )
    .await;

    let req = test::TestRequest::get().uri("/api/nope").to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    let body: Value = test::read_body_json(res).await;
    assert_eq!(body["error"], "not found");
}
