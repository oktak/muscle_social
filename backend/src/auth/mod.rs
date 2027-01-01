use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use actix_web::cookie::{time::Duration as CookieDuration, Cookie, SameSite};
use actix_web::dev::Payload;
use actix_web::{web, FromRequest, HttpRequest, HttpResponse};
use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::{Duration as ChronoDuration, FixedOffset, Utc};
use serde::Serialize;
use sqlx::AnyPool;

use crate::error::{AppError, AppResult};

pub const DAILY_WORD_LIMIT: i64 = 280;
pub const DAILY_POST_LIMIT: i64 = 20;
const SESSION_DAYS: i64 = 14;

#[derive(Clone, Debug, Serialize)]
pub struct AuthUser {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub role: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Usage {
    pub day: String,
    pub used: i64,
    pub limit: i64,
    pub remaining: i64,
}

pub fn now_utc() -> String {
    Utc::now().to_rfc3339()
}

pub fn hk_today() -> String {
    let hk = FixedOffset::east_opt(8 * 3600).expect("valid Hong Kong offset");
    Utc::now().with_timezone(&hk).format("%Y-%m-%d").to_string()
}

pub fn hk_day_bounds() -> (String, String) {
    let hk = FixedOffset::east_opt(8 * 3600).expect("valid Hong Kong offset");
    let today = Utc::now().with_timezone(&hk).date_naive();
    let start = today
        .and_hms_opt(0, 0, 0)
        .expect("valid Hong Kong midnight")
        .and_local_timezone(hk)
        .single()
        .expect("valid Hong Kong midnight");
    let end = start + ChronoDuration::days(1);
    (start.to_utc().to_rfc3339(), end.to_utc().to_rfc3339())
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| AppError::Internal(format!("could not hash password: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn session_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub async fn create_session<'e, E>(executor: E, user_id: &str) -> AppResult<String>
where
    E: sqlx::Executor<'e, Database = sqlx::Any>,
{
    let token = session_token();
    let created_at = now_utc();
    let expires_at = (Utc::now() + chrono::Duration::days(SESSION_DAYS)).to_rfc3339();

    sqlx::query("INSERT INTO sessions (token, user_id, created_at, expires_at) VALUES ($1, $2, $3, $4)")
        .bind(&token)
        .bind(user_id)
        .bind(created_at)
        .bind(expires_at)
        .execute(executor)
        .await?;

    Ok(token)
}

pub async fn delete_session<'e, E>(executor: E, token: &str) -> AppResult<()>
where
    E: sqlx::Executor<'e, Database = sqlx::Any>,
{
    sqlx::query("DELETE FROM sessions WHERE token = $1")
        .bind(token)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn user_from_token(pool: &AnyPool, token: &str) -> AppResult<Option<AuthUser>> {
    let row = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT u.id, u.email, u.display_name, u.role
         FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token = $1 AND s.expires_at > $2",
    )
    .bind(token)
    .bind(now_utc())
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(id, email, display_name, role)| AuthUser {
        id,
        email,
        display_name,
        role,
    }))
}

pub async fn usage_today(pool: &AnyPool, user_id: &str) -> AppResult<Usage> {
    let day = hk_today();
    let used: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(words), 0) FROM comment_usage WHERE user_id = $1 AND day = $2",
    )
    .bind(user_id)
    .bind(&day)
    .fetch_one(pool)
    .await?;

    Ok(Usage {
        day,
        used,
        limit: DAILY_WORD_LIMIT,
        remaining: (DAILY_WORD_LIMIT - used).max(0),
    })
}

pub fn set_session_cookie(mut res: HttpResponse, token: &str, secure: bool) -> AppResult<HttpResponse> {
    let mut cookie = Cookie::new("sid", token.to_owned());
    cookie.set_http_only(true);
    cookie.set_path("/");
    cookie.set_same_site(SameSite::Lax);
    cookie.set_secure(secure);
    cookie.set_max_age(CookieDuration::days(SESSION_DAYS));

    res.add_cookie(&cookie)
        .map_err(|e| AppError::Internal(format!("could not set session cookie: {e}")))?;
    Ok(res)
}

pub fn clear_session_cookie(mut res: HttpResponse, secure: bool) -> AppResult<HttpResponse> {
    let mut cookie = Cookie::new("sid", "");
    cookie.set_http_only(true);
    cookie.set_path("/");
    cookie.set_same_site(SameSite::Lax);
    cookie.set_secure(secure);
    cookie.set_max_age(CookieDuration::new(0, 0));

    res.add_cookie(&cookie)
        .map_err(|e| AppError::Internal(format!("could not clear session cookie: {e}")))?;
    Ok(res)
}

#[derive(Default)]
pub struct RateLimiter {
    hits: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn check(&self, key: &str, limit: usize, window: Duration) -> AppResult<()> {
        let now = Instant::now();
        let mut hits = self
            .hits
            .lock()
            .map_err(|_| AppError::Internal("rate limiter unavailable".into()))?;
        let entry = hits.entry(key.to_owned()).or_default();
        entry.retain(|at| now.duration_since(*at) < window);

        if entry.len() >= limit {
            return Err(AppError::TooManyRequests(
                "too many attempts, please try again soon".into(),
            ));
        }

        entry.push(now);
        Ok(())
    }
}

impl FromRequest for AuthUser {
    type Error = AppError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            let pool = req
                .app_data::<web::Data<AnyPool>>()
                .cloned()
                .ok_or_else(|| AppError::Internal("database pool missing".into()))?;
            let token = req
                .cookie("sid")
                .map(|c| c.value().to_string())
                .ok_or_else(|| AppError::Unauthorized("login required".into()))?;

            user_from_token(pool.as_ref(), &token)
                .await?
                .ok_or_else(|| AppError::Unauthorized("login required".into()))
        })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct RequireAdmin(pub AuthUser);

impl FromRequest for RequireAdmin {
    type Error = AppError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            let user = AuthUser::extract(&req).await?;
            if user.role != "admin" {
                return Err(AppError::Forbidden("admin only".into()));
            }
            Ok(RequireAdmin(user))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_hash_and_verify() {
        let hash = hash_password("deadlift123").unwrap();
        assert!(hash.starts_with("$argon2"));
        assert!(verify_password("deadlift123", &hash));
        assert!(!verify_password("wrong-password", &hash));
    }

    #[test]
    fn session_tokens_are_long_hex_strings() {
        let a = session_token();
        let b = session_token();
        assert_eq!(a.len(), 64);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn rate_limiter_blocks_after_the_limit() {
        let limiter = RateLimiter::default();
        let window = Duration::from_secs(60);
        assert!(limiter.check("ip:1", 2, window).is_ok());
        assert!(limiter.check("ip:1", 2, window).is_ok());
        assert!(limiter.check("ip:1", 2, window).is_err());
        assert!(limiter.check("ip:2", 2, window).is_ok());
    }
}
