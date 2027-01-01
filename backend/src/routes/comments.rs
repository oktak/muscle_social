use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::AnyPool;
use uuid::Uuid;

use crate::auth::{self, AuthUser};
use crate::error::{AppError, AppResult};
use crate::words::count_words;

#[derive(Deserialize)]
pub struct MuscleQuery {
    pub muscle: String,
}

#[derive(Deserialize)]
pub struct CommentBody {
    pub muscle_slug: String,
    pub body: String,
}

#[derive(Deserialize)]
pub struct IdParam {
    pub id: String,
}

#[derive(Serialize)]
pub struct CommentJson {
    pub id: String,
    pub muscle_slug: String,
    pub user_id: String,
    pub display_name: String,
    pub body: String,
    pub word_count: i64,
    pub created_at: String,
}

fn limit_exceeded(remaining: i64) -> HttpResponse {
    HttpResponse::TooManyRequests().json(json!({
        "error": "daily word limit reached",
        "remaining": remaining,
    }))
}

pub fn mount(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/comments")
            .route("", web::get().to(list))
            .route("", web::post().to(create))
            .route("/mine", web::get().to(mine))
            .route("/{id}", web::delete().to(remove)),
    );
}

pub async fn usage(user: AuthUser, pool: web::Data<AnyPool>) -> AppResult<HttpResponse> {
    Ok(HttpResponse::Ok().json(auth::usage_today(pool.as_ref(), &user.id).await?))
}

async fn mine(user: AuthUser, pool: web::Data<AnyPool>) -> AppResult<HttpResponse> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, i64, String)>(
        "SELECT c.id, c.muscle_slug, c.user_id, u.display_name, c.body, c.word_count, c.created_at
         FROM comments c JOIN users u ON u.id = c.user_id
         WHERE c.user_id = $1
         ORDER BY c.created_at DESC
         LIMIT 100",
    )
    .bind(&user.id)
    .fetch_all(pool.as_ref())
    .await?;

    let items: Vec<CommentJson> = rows
        .into_iter()
        .map(
            |(id, muscle_slug, user_id, display_name, body, word_count, created_at)| CommentJson {
                id,
                muscle_slug,
                user_id,
                display_name,
                body,
                word_count,
                created_at,
            },
        )
        .collect();
    Ok(HttpResponse::Ok().json(json!({ "items": items })))
}

async fn list(query: web::Query<MuscleQuery>, pool: web::Data<AnyPool>) -> AppResult<HttpResponse> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, i64, String)>(
        "SELECT c.id, c.muscle_slug, c.user_id, u.display_name, c.body, c.word_count, c.created_at
         FROM comments c JOIN users u ON u.id = c.user_id
         WHERE c.muscle_slug = $1
         ORDER BY c.created_at DESC",
    )
    .bind(&query.muscle)
    .fetch_all(pool.as_ref())
    .await?;

    let items: Vec<CommentJson> = rows
        .into_iter()
        .map(
            |(id, muscle_slug, user_id, display_name, body, word_count, created_at)| CommentJson {
                id,
                muscle_slug,
                user_id,
                display_name,
                body,
                word_count,
                created_at,
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(json!({ "items": items })))
}

async fn create(
    user: AuthUser,
    pool: web::Data<AnyPool>,
    body: web::Json<CommentBody>,
) -> AppResult<HttpResponse> {
    let muscle_slug = body.muscle_slug.trim();
    let text = body.body.trim();
    if muscle_slug.is_empty() || muscle_slug.len() > 200 {
        return Err(AppError::BadRequest("invalid muscle target".into()));
    }
    if text.is_empty() {
        return Err(AppError::BadRequest("comment is empty".into()));
    }

    let words = count_words(text) as i64;
    let usage = auth::usage_today(pool.as_ref(), &user.id).await?;
    if words > usage.remaining {
        return Ok(limit_exceeded(usage.remaining));
    }

    let id = Uuid::new_v4().to_string();
    let created_at = auth::now_utc();
    let day = auth::hk_today();

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO comments (id, muscle_slug, user_id, body, word_count, created_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&id)
    .bind(muscle_slug)
    .bind(&user.id)
    .bind(text)
    .bind(words)
    .bind(&created_at)
    .execute(&mut *tx)
    .await?;

    let updated = sqlx::query(
        "INSERT INTO comment_usage (user_id, day, words) VALUES ($1, $2, $3)
         ON CONFLICT(user_id, day) DO UPDATE
         SET words = comment_usage.words + excluded.words
         WHERE comment_usage.words + excluded.words <= $4",
    )
    .bind(&user.id)
    .bind(&day)
    .bind(words)
    .bind(auth::DAILY_WORD_LIMIT)
    .execute(&mut *tx)
    .await?;

    if updated.rows_affected() == 0 {
        return Ok(limit_exceeded(0));
    }
    tx.commit().await?;

    let usage = auth::usage_today(pool.as_ref(), &user.id).await?;
    Ok(HttpResponse::Ok().json(json!({
        "comment": CommentJson {
            id,
            muscle_slug: muscle_slug.to_string(),
            user_id: user.id,
            display_name: user.display_name,
            body: text.to_string(),
            word_count: words,
            created_at,
        },
        "usage": usage,
    })))
}

async fn remove(
    path: web::Path<IdParam>,
    user: AuthUser,
    pool: web::Data<AnyPool>,
) -> AppResult<HttpResponse> {
    let owner: Option<String> = sqlx::query_scalar("SELECT user_id FROM comments WHERE id = $1")
        .bind(&path.id)
        .fetch_optional(pool.as_ref())
        .await?;

    let Some(owner) = owner else {
        return Err(AppError::NotFound("comment not found".into()));
    };
    if owner != user.id && user.role != "admin" {
        return Err(AppError::Forbidden("not your comment".into()));
    }

    sqlx::query("DELETE FROM comments WHERE id = $1")
        .bind(&path.id)
        .execute(pool.as_ref())
        .await?;

    let usage = auth::usage_today(pool.as_ref(), &user.id).await?;
    Ok(HttpResponse::Ok().json(json!({ "ok": true, "usage": usage })))
}
