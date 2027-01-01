use std::time::Duration;

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::AnyPool;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::auth::{self, AuthUser};
use crate::config::Config;
use crate::error::{AppError, AppResult};

static REGISTER_LOCK: std::sync::OnceLock<Mutex<()>> = std::sync::OnceLock::new();

fn register_lock() -> &'static Mutex<()> {
    REGISTER_LOCK.get_or_init(|| Mutex::new(()))
}

#[derive(Deserialize)]
pub struct RegisterBody {
    pub email: String,
    pub password: String,
    pub display_name: String,
}

#[derive(Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct UserJson {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct MeJson {
    #[serde(flatten)]
    pub user: UserJson,
    pub usage: auth::Usage,
}

impl From<AuthUser> for UserJson {
    fn from(user: AuthUser) -> Self {
        Self {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            role: user.role,
        }
    }
}

fn clean_email(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

fn validate_email_password(email: &str, password: &str) -> AppResult<String> {
    let email = clean_email(email);
    if email.len() < 5 || !email.contains('@') || !email.contains('.') {
        return Err(AppError::BadRequest("enter a valid email address".into()));
    }
    if password.len() < 8 {
        return Err(AppError::BadRequest(
            "password must be at least 8 characters".into(),
        ));
    }
    Ok(email)
}

fn check_rate(req: &HttpRequest, limiter: &web::Data<auth::RateLimiter>) -> AppResult<()> {
    let ip = req
        .connection_info()
        .realip_remote_addr()
        .unwrap_or("unknown")
        .to_string();
    limiter.check(&format!("auth:{ip}"), 10, Duration::from_secs(60))
}

pub fn mount(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login))
            .route("/logout", web::post().to(logout))
            .route("/me", web::get().to(me)),
    );
}

async fn register(
    req: HttpRequest,
    pool: web::Data<AnyPool>,
    cfg: web::Data<Config>,
    limiter: web::Data<auth::RateLimiter>,
    body: web::Json<RegisterBody>,
) -> AppResult<HttpResponse> {
    check_rate(&req, &limiter)?;

    let email = validate_email_password(&body.email, &body.password)?;
    let display_name = body.display_name.trim().to_string();
    if display_name.is_empty() {
        return Err(AppError::BadRequest("display name is required".into()));
    }

    let password_hash = auth::hash_password(&body.password)?;
    let _guard = register_lock().lock().await;

    let mut tx = pool.begin().await?;
    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *tx)
        .await?;
    let role = if user_count == 0 { "admin" } else { "member" };

    let id = Uuid::new_v4().to_string();
    let created_at = auth::now_utc();
    let inserted = sqlx::query(
        "INSERT INTO users (id, email, password_hash, display_name, role, created_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&id)
    .bind(&email)
    .bind(&password_hash)
    .bind(&display_name)
    .bind(role)
    .bind(created_at)
    .execute(&mut *tx)
    .await;

    match inserted {
        Ok(_) => {}
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(AppError::Conflict("email is already registered".into()));
        }
        Err(e) => return Err(e.into()),
    }

    let token = auth::create_session(&mut *tx, &id).await?;
    tx.commit().await?;

    let usage = auth::usage_today(pool.as_ref(), &id).await?;
    let body = MeJson {
        user: UserJson {
            id,
            email,
            display_name,
            role: role.to_string(),
        },
        usage,
    };

    auth::set_session_cookie(
        HttpResponse::Ok().json(body),
        &token,
        cfg.cookie_secure,
    )
}

async fn login(
    req: HttpRequest,
    pool: web::Data<AnyPool>,
    cfg: web::Data<Config>,
    limiter: web::Data<auth::RateLimiter>,
    body: web::Json<LoginBody>,
) -> AppResult<HttpResponse> {
    check_rate(&req, &limiter)?;

    let email = validate_email_password(&body.email, &body.password)?;
    let row = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT id, email, display_name, role, password_hash FROM users WHERE email = $1",
    )
    .bind(&email)
    .fetch_optional(pool.as_ref())
    .await?;

    let Some((id, email, display_name, role, password_hash)) = row else {
        return Err(AppError::Unauthorized("invalid email or password".into()));
    };

    if !auth::verify_password(&body.password, &password_hash) {
        return Err(AppError::Unauthorized("invalid email or password".into()));
    }

    let token = auth::create_session(pool.as_ref(), &id).await?;
    let usage = auth::usage_today(pool.as_ref(), &id).await?;
    let body = MeJson {
        user: UserJson {
            id,
            email,
            display_name,
            role,
        },
        usage,
    };

    auth::set_session_cookie(
        HttpResponse::Ok().json(body),
        &token,
        cfg.cookie_secure,
    )
}

async fn logout(
    req: HttpRequest,
    _user: AuthUser,
    pool: web::Data<AnyPool>,
    cfg: web::Data<Config>,
) -> AppResult<HttpResponse> {
    let token = req
        .cookie("sid")
        .map(|c| c.value().to_string())
        .ok_or_else(|| AppError::Unauthorized("login required".into()))?;
    auth::delete_session(pool.as_ref(), &token).await?;

    auth::clear_session_cookie(
        HttpResponse::Ok().json(json!({ "ok": true })),
        cfg.cookie_secure,
    )
}

async fn me(user: AuthUser, pool: web::Data<AnyPool>) -> AppResult<HttpResponse> {
    let usage = auth::usage_today(pool.as_ref(), &user.id).await?;
    Ok(HttpResponse::Ok().json(MeJson {
        user: user.into(),
        usage,
    }))
}
