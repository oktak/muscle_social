use actix_web::{
    http::{header, StatusCode},
    test, web, App,
};
use muscle_api::auth::{hk_today, RateLimiter};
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
async fn public_list_and_posting_count_words() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let cookie = register_cookie!(&app, "ada@example.com", "Ada");

    let first = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/comments")
            .insert_header((header::COOKIE, cookie.clone()))
            .set_json(json!({
                "muscle_slug": "latissimus-dorsi",
                "body": "great deadlift tip",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(first.status(), StatusCode::OK);
    let first_body: Value = test::read_body_json(first).await;
    assert_eq!(first_body["comment"]["word_count"], 3);
    assert_eq!(first_body["comment"]["display_name"], "Ada");
    assert_eq!(first_body["usage"]["remaining"], 277);

    let second = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/comments")
            .insert_header((header::COOKIE, cookie))
            .set_json(json!({
                "muscle_slug": "mesh:latissimus dorsi",
                "body": "背闊肌訓練重點",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(second.status(), StatusCode::OK);
    let second_body: Value = test::read_body_json(second).await;
    assert_eq!(second_body["comment"]["word_count"], 7);
    assert_eq!(second_body["usage"]["remaining"], 270);

    let list = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/comments?muscle=latissimus-dorsi")
            .to_request(),
    )
    .await;
    assert_eq!(list.status(), StatusCode::OK);
    let list_body: Value = test::read_body_json(list).await;
    assert_eq!(list_body["items"].as_array().unwrap().len(), 1);
    assert_eq!(list_body["items"][0]["body"], "great deadlift tip");

    let mesh_list = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/comments?muscle=mesh%3Alatissimus%20dorsi")
            .to_request(),
    )
    .await;
    assert_eq!(mesh_list.status(), StatusCode::OK);
    let mesh_body: Value = test::read_body_json(mesh_list).await;
    assert_eq!(mesh_body["items"].as_array().unwrap().len(), 1);
    assert_eq!(mesh_body["items"][0]["body"], "背闊肌訓練重點");
}

#[actix_web::test]
async fn over_budget_comment_returns_429_with_remaining() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let cookie = register_cookie!(&app, "budget@example.com", "Budget");
    let user_id: String =
        sqlx::query_scalar("SELECT id FROM users WHERE email = ?")
            .bind("budget@example.com")
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query("INSERT INTO comment_usage (user_id, day, words) VALUES (?, ?, 279)")
        .bind(&user_id)
        .bind(hk_today())
        .execute(&pool)
        .await
        .unwrap();

    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/comments")
            .insert_header((header::COOKIE, cookie.clone()))
            .set_json(json!({
                "muscle_slug": "latissimus-dorsi",
                "body": "great deadlift tip",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    let body: Value = test::read_body_json(res).await;
    assert_eq!(body["remaining"], 1);
    assert!(body["error"].as_str().unwrap().contains("limit"));

    let usage = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/usage")
            .insert_header((header::COOKIE, cookie))
            .to_request(),
    )
    .await;
    assert_eq!(usage.status(), StatusCode::OK);
    let usage_body: Value = test::read_body_json(usage).await;
    assert_eq!(usage_body["remaining"], 1);
}

#[actix_web::test]
async fn comments_require_login_and_non_empty_body() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let no_cookie = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/comments")
            .set_json(json!({
                "muscle_slug": "latissimus-dorsi",
                "body": "hello",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(no_cookie.status(), StatusCode::UNAUTHORIZED);

    let cookie = register_cookie!(&app, "writer@example.com", "Writer");
    let empty = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/comments")
            .insert_header((header::COOKIE, cookie))
            .set_json(json!({
                "muscle_slug": "latissimus-dorsi",
                "body": "   ",
            }))
            .to_request(),
    )
    .await;
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn my_comments_lists_only_own_comments() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let a = register_cookie!(&app, "a2@example.com", "A");
    let b = register_cookie!(&app, "b2@example.com", "B");

    for (cookie, body) in [(&a, "mine"), (&b, "yours")] {
        let res = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/comments")
                .insert_header((header::COOKIE, cookie.clone()))
                .set_json(json!({"muscle_slug":"latissimus-dorsi","body": body}))
                .to_request(),
        )
        .await;
        assert_eq!(res.status(), StatusCode::OK);
    }

    let mine = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/comments/mine")
            .insert_header((header::COOKIE, a))
            .to_request(),
    )
    .await;
    assert_eq!(mine.status(), StatusCode::OK);
    let body: Value = test::read_body_json(mine).await;
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["body"], "mine");
}

#[actix_web::test]
async fn delete_allows_owner_or_admin_without_refund() {
    let pool = fresh_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(test_config()))
            .app_data(web::Data::new(RateLimiter::default()))
            .configure(routes::mount),
    )
    .await;

    let admin = register_cookie!(&app, "boss@example.com", "Boss");
    let owner = register_cookie!(&app, "owner@example.com", "Owner");
    let other = register_cookie!(&app, "other@example.com", "Other");

    let post = |cookie: &str, body: &str| {
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/comments")
                .insert_header((header::COOKIE, cookie.to_string()))
                .set_json(json!({
                    "muscle_slug": "latissimus-dorsi",
                    "body": body,
                }))
                .to_request(),
        )
    };

    let first = post(&owner, "one two").await;
    assert_eq!(first.status(), StatusCode::OK);
    let first_body: Value = test::read_body_json(first).await;
    let first_id = first_body["comment"]["id"].as_str().unwrap().to_string();

    let second = post(&other, "three four").await;
    assert_eq!(second.status(), StatusCode::OK);
    let second_body: Value = test::read_body_json(second).await;
    let second_id = second_body["comment"]["id"].as_str().unwrap().to_string();

    let forbidden = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!("/api/comments/{first_id}"))
            .insert_header((header::COOKIE, other.clone()))
            .to_request(),
    )
    .await;
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let own = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!("/api/comments/{first_id}"))
            .insert_header((header::COOKIE, owner.clone()))
            .to_request(),
    )
    .await;
    assert_eq!(own.status(), StatusCode::OK);

    let usage = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/usage")
            .insert_header((header::COOKIE, owner))
            .to_request(),
    )
    .await;
    let usage_body: Value = test::read_body_json(usage).await;
    assert_eq!(usage_body["used"], 2);

    let admin_delete = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(&format!("/api/comments/{second_id}"))
            .insert_header((header::COOKIE, admin))
            .to_request(),
    )
    .await;
    assert_eq!(admin_delete.status(), StatusCode::OK);

    let empty = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/comments?muscle=latissimus-dorsi")
            .to_request(),
    )
    .await;
    let empty_body: Value = test::read_body_json(empty).await;
    assert_eq!(empty_body["items"].as_array().unwrap().len(), 0);
}
