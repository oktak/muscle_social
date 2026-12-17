use actix_web::{http::{header, StatusCode}, test, web, App};
use muscle_api::auth::RateLimiter;
use muscle_api::{config::Config, db, routes};
use serde_json::{json, Value};

async fn fresh_pool() -> sqlx::AnyPool {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| sqlx::any::install_default_drivers());
    let pool = sqlx::any::AnyPoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    pool
}
fn test_config(key: Option<String>) -> Config {
    Config {
        database_url: "sqlite::memory:".into(),
        frontend_origins: vec!["http://localhost:5173".into()],
        port: 8081,
        session_secret: "test-secret".into(),
        cookie_secure: false,
        deepseek_api_key: key,
        deepseek_api_url: "https://api.deepseek.com/chat/completions".into(),
        deepseek_model: "deepseek-chat".into(),
    }
}
fn request_cookie(set_cookie: &str) -> String { set_cookie.split(';').next().unwrap().to_string() }
macro_rules! register_cookie {
    ($app:expr, $email:expr, $name:expr) => {{
        let res = test::call_service($app, test::TestRequest::post().uri("/api/auth/register").set_json(json!({"email":$email,"password":"deadlift123","display_name":$name})).to_request()).await;
        assert_eq!(res.status(), StatusCode::OK);
        let set_cookie = res.headers().get(header::SET_COOKIE).unwrap().to_str().unwrap().to_string();
        request_cookie(&set_cookie)
    }};
}

#[actix_web::test]
async fn detect_requires_login_and_configured_key() {
    let pool = fresh_pool().await;
    let app = test::init_service(App::new().app_data(web::Data::new(pool.clone())).app_data(web::Data::new(test_config(None))).app_data(web::Data::new(RateLimiter::default())).configure(routes::mount)).await;

    let no_login = test::call_service(&app, test::TestRequest::post().uri("/api/ai/detect").set_json(json!({"url":"https://example.com"})).to_request()).await;
    assert_eq!(no_login.status(), StatusCode::UNAUTHORIZED);

    let cookie = register_cookie!(&app, "a@example.com", "A");
    let no_key = test::call_service(&app, test::TestRequest::post().uri("/api/ai/detect").insert_header((header::COOKIE, cookie.clone())).set_json(json!({"url":"https://example.com"})).to_request()).await;
    assert_eq!(no_key.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body: Value = test::read_body_json(no_key).await;
    assert_eq!(body["error"], "auto-detect is not configured");

    let bad = test::call_service(&app, test::TestRequest::post().uri("/api/ai/detect").insert_header((header::COOKIE, cookie)).set_json(json!({"url":"ftp://example.com"})).to_request()).await;
    // key is missing so 503 happens before url validation? in our code key check comes first
    assert_eq!(bad.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[actix_web::test]
async fn detect_rejects_bad_url_when_key_present() {
    let pool = fresh_pool().await;
    let app = test::init_service(App::new().app_data(web::Data::new(pool)).app_data(web::Data::new(test_config(Some("test-key".into())))).app_data(web::Data::new(RateLimiter::default())).configure(routes::mount)).await;
    let cookie = register_cookie!(&app, "b@example.com", "B");
    let bad = test::call_service(&app, test::TestRequest::post().uri("/api/ai/detect").insert_header((header::COOKIE, cookie)).set_json(json!({"url":"not-a-url"})).to_request()).await;
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
}
