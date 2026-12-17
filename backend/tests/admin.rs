use actix_web::{
    http::{header, StatusCode},
    test, web, App,
};
use muscle_api::auth::RateLimiter;
use muscle_api::{config::Config, db, routes};
use serde_json::{json, Value};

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

#[actix_web::test]
async fn admin_reviews_posts_and_rejected_stays_hidden() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let admin_cookie = register_cookie!(&app, "admin@example.com", "Admin");
    let member_cookie = register_cookie!(&app, "member@example.com", "Member");

    let first: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/posts")
                .insert_header((header::COOKIE, member_cookie.clone()))
                .set_json(json!({
                    "url": "https://threads.com/@member/post/1",
                    "muscle_slug": "latissimus-dorsi",
                    "tab": "misinfo",
                    "category": "training",
                    "note": "source 1",
                    "lang": "en",
                }))
                .to_request(),
        )
        .await,
    )
    .await;
    let second: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/posts")
                .insert_header((header::COOKIE, member_cookie.clone()))
                .set_json(json!({
                    "url": "https://threads.com/@member/post/2",
                    "muscle_slug": "latissimus-dorsi",
                    "tab": "misinfo",
                    "category": "stretch",
                    "note": "source 2",
                    "lang": "en",
                }))
                .to_request(),
        )
        .await,
    )
    .await;

    let first_id = first["post"]["id"].as_str().unwrap();
    let second_id = second["post"]["id"].as_str().unwrap();

    let forbidden = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/admin/posts")
            .insert_header((header::COOKIE, member_cookie))
            .to_request(),
    )
    .await;
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let queue: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/admin/posts?status=pending")
                .insert_header((header::COOKIE, admin_cookie.clone()))
                .to_request(),
        )
        .await,
    )
    .await;
    assert_eq!(queue["items"].as_array().unwrap().len(), 2);

    let approved = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/admin/posts/{first_id}/review"))
            .insert_header((header::COOKIE, admin_cookie.clone()))
            .set_json(json!({ "action": "approve" }))
            .to_request(),
    )
    .await;
    assert_eq!(approved.status(), StatusCode::OK);
    let approved_body: Value = test::read_body_json(approved).await;
    assert_eq!(approved_body["post"]["status"], "approved");
    assert!(approved_body["post"]["reviewed_at"].is_string());

    let public: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/posts?muscle=latissimus-dorsi&tab=misinfo")
                .to_request(),
        )
        .await,
    )
    .await;
    assert_eq!(public["items"].as_array().unwrap().len(), 1);
    assert_eq!(public["items"][0]["id"], first_id);

    let rejected = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/admin/posts/{second_id}/review"))
            .insert_header((header::COOKIE, admin_cookie.clone()))
            .set_json(json!({ "action": "reject" }))
            .to_request(),
    )
    .await;
    assert_eq!(rejected.status(), StatusCode::OK);

    let public: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/posts?muscle=latissimus-dorsi&tab=misinfo")
                .to_request(),
        )
        .await,
    )
    .await;
    assert_eq!(public["items"].as_array().unwrap().len(), 1);

    let rejected_queue: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/admin/posts?status=rejected")
                .insert_header((header::COOKIE, admin_cookie.clone()))
                .to_request(),
        )
        .await,
    )
    .await;
    assert_eq!(rejected_queue["items"].as_array().unwrap().len(), 1);
    assert_eq!(rejected_queue["items"][0]["status"], "rejected");

    let again = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/admin/posts/{first_id}/review"))
            .insert_header((header::COOKIE, admin_cookie))
            .set_json(json!({ "action": "reject" }))
            .to_request(),
    )
    .await;
    assert_eq!(again.status(), StatusCode::CONFLICT);
}
