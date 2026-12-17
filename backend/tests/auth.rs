use actix_web::{
    http::{header, StatusCode},
    test, web, App,
};
use muscle_api::{auth::RateLimiter, config::Config, db, routes};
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

#[actix_web::test]
async fn first_registration_becomes_admin_and_sets_cookie() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "email": "Admin@Example.com",
                "password": "deadlift123",
                "display_name": "Ada"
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
    assert!(set_cookie.contains("sid="));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));
    assert!(set_cookie.contains("Path=/"));
    assert!(!set_cookie.contains("Secure"));

    let body: Value = test::read_body_json(res).await;
    assert_eq!(body["email"], "admin@example.com");
    assert_eq!(body["role"], "admin");
    assert_eq!(body["usage"]["remaining"], 280);

    let cookie = request_cookie(&set_cookie);
    let me = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header((header::COOKIE, cookie))
            .to_request(),
    )
    .await;
    assert_eq!(me.status(), StatusCode::OK);
    let me_body: Value = test::read_body_json(me).await;
    assert_eq!(me_body["role"], "admin");

    let no_cookie = test::call_service(
        &app,
        test::TestRequest::get().uri("/api/auth/me").to_request(),
    )
    .await;
    assert_eq!(no_cookie.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn second_user_is_member_and_duplicate_email_conflicts() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    for (email, name, expected_role) in [
        ("one@example.com", "One", "admin"),
        ("two@example.com", "Two", "member"),
    ] {
        let res = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/auth/register")
                .set_json(json!({
                    "email": email,
                    "password": "deadlift123",
                    "display_name": name
                }))
                .to_request(),
        )
        .await;
        assert_eq!(res.status(), StatusCode::OK);
        let body: Value = test::read_body_json(res).await;
        assert_eq!(body["role"], expected_role);
    }

    let duplicate = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "email": "ONE@example.com",
                "password": "deadlift123",
                "display_name": "Again"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::CONFLICT);
}

#[actix_web::test]
async fn login_sets_cookie_and_bad_password_fails() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let register = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "email": "member@example.com",
                "password": "squat1234",
                "display_name": "Member"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(register.status(), StatusCode::OK);

    let good = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "email": "MEMBER@example.com",
                "password": "squat1234"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(good.status(), StatusCode::OK);
    assert!(good.headers().get(header::SET_COOKIE).is_some());
    let body: Value = test::read_body_json(good).await;
    assert_eq!(body["display_name"], "Member");

    let bad = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/login")
            .set_json(json!({
                "email": "member@example.com",
                "password": "wrongpassword"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(bad.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn logout_deletes_session_and_clears_cookie() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let register = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "email": "logout@example.com",
                "password": "deadlift123",
                "display_name": "Log Out"
            }))
            .to_request(),
    )
    .await;
    let set_cookie = register
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    let cookie = request_cookie(&set_cookie);

    let logout = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/logout")
            .insert_header((header::COOKIE, cookie.clone()))
            .to_request(),
    )
    .await;
    assert_eq!(logout.status(), StatusCode::OK);
    let cleared = logout
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(cleared.contains("Max-Age=0"));

    let me = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/auth/me")
            .insert_header((header::COOKIE, cookie))
            .to_request(),
    )
    .await;
    assert_eq!(me.status(), StatusCode::UNAUTHORIZED);

    let no_cookie = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/logout")
            .to_request(),
    )
    .await;
    assert_eq!(no_cookie.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn login_and_register_share_one_rate_limit() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    for _ in 0..10 {
        let bad = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/auth/login")
                .set_json(json!({
                    "email": "shared@example.com",
                    "password": "wrongpassword"
                }))
                .to_request(),
        )
        .await;
        assert_eq!(bad.status(), StatusCode::UNAUTHORIZED);
    }

    let blocked = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/auth/register")
            .set_json(json!({
                "email": "shared@example.com",
                "password": "deadlift123",
                "display_name": "Shared"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}
