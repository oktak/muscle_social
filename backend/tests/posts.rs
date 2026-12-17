use actix_web::{
    http::{header, StatusCode},
    test, web, App,
};
use muscle_api::auth::{now_utc, RateLimiter};
use muscle_api::{config::Config, db, routes};
use serde_json::{json, Value};
use uuid::Uuid;

async fn fresh_pool() -> sqlx::AnyPool {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| sqlx::any::install_default_drivers());

    let pool = sqlx::any::AnyPoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    db::run_migrations(&pool).await.unwrap();
    pool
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

fn request_cookie(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap().to_string()
}

macro_rules! register_cookie {
    ($app:expr, $email:expr, $name:expr) => {{
        let res = test::call_service(
            $app,
            test::TestRequest::post()
                .uri("/api/auth/register")
                .set_json(json!({
                    "email": $email,
                    "password": "deadlift123",
                    "display_name": $name,
                }))
                .to_request(),
        )
        .await;
        assert_eq!(res.status(), StatusCode::OK);
        let set_cookie = res
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        request_cookie(&set_cookie)
    }};
}

fn post_json(url: &str, tab: &str) -> Value {
    json!({
        "url": url,
        "muscle_slug": "latissimus-dorsi",
        "tab": tab,
        "category": "training",
        "note": "checked by coach",
        "title": "A useful thread",
        "platform": "threads",
        "lang": "en",
    })
}

#[actix_web::test]
async fn member_submits_pending_and_public_list_stays_approved_only() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let cookie = register_cookie!(&app, "ada@example.com", "Ada");

    let submitted = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/posts")
            .insert_header((header::COOKIE, cookie))
            .set_json(post_json("https://threads.com/@coach/post/1", "myth"))
            .to_request(),
    )
    .await;
    assert_eq!(submitted.status(), StatusCode::OK);
    let body: Value = test::read_body_json(submitted).await;
    assert_eq!(body["post"]["status"], "pending");
    assert_eq!(body["post"]["platform"], "threads");
    assert_eq!(body["remaining"], 19);

    let public: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/posts?muscle=latissimus-dorsi")
                .to_request(),
        )
        .await,
    )
    .await;
    assert_eq!(public["items"].as_array().unwrap().len(), 0);

    let id = Uuid::new_v4().to_string();
    let now = now_utc();
    sqlx::query(
        "INSERT INTO social_posts
         (id, url, platform, title, muscle_slug, tab, category, note, lang,
          submitted_by, status, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, 'approved', ?)",
    )
    .bind(&id)
    .bind("https://threads.com/@coach/post/2")
    .bind("threads")
    .bind("Approved thread")
    .bind("latissimus-dorsi")
    .bind("myth")
    .bind("training")
    .bind("approved note")
    .bind("en")
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();

    let public: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/posts?muscle=latissimus-dorsi&tab=myth")
                .to_request(),
        )
        .await,
    )
    .await;
    assert_eq!(public["items"].as_array().unwrap().len(), 1);
    assert_eq!(public["items"][0]["title"], "Approved thread");
}

#[actix_web::test]
async fn post_submission_requires_login_and_valid_fields() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let no_login = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/posts")
            .set_json(post_json("https://threads.com/post/1", "myth"))
            .to_request(),
    )
    .await;
    assert_eq!(no_login.status(), StatusCode::UNAUTHORIZED);

    let cookie = register_cookie!(&app, "grace@example.com", "Grace");

    let bad_tab = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/posts")
            .insert_header((header::COOKIE, cookie.clone()))
            .set_json(post_json("https://threads.com/post/1", "gossip"))
            .to_request(),
    )
    .await;
    assert_eq!(bad_tab.status(), StatusCode::BAD_REQUEST);

    let bad_url = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/posts")
            .insert_header((header::COOKIE, cookie))
            .set_json(post_json("ftp://threads.com/post/1", "myth"))
            .to_request(),
    )
    .await;
    assert_eq!(bad_url.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn twenty_first_post_returns_429_with_remaining() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let cookie = register_cookie!(&app, "limit@example.com", "Limit");

    for i in 0..20 {
        let res = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/posts")
                .insert_header((header::COOKIE, cookie.clone()))
                .set_json(post_json(&format!("https://threads.com/post/{i}"), "myth"))
                .to_request(),
        )
        .await;
        assert_eq!(res.status(), StatusCode::OK);
    }

    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/posts")
            .insert_header((header::COOKIE, cookie))
            .set_json(post_json("https://threads.com/post/21", "myth"))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    let body: Value = test::read_body_json(res).await;
    assert_eq!(body["error"], "daily post limit reached");
    assert_eq!(body["remaining"], 0);
}
