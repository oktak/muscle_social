use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::AnyPool;
use uuid::Uuid;

use crate::auth::{self, AuthUser};
use crate::error::{AppError, AppResult};

pub const TABS: [&str; 3] = ["myth", "misinfo", "effective"];
pub const CATEGORIES: [&str; 4] = ["training", "stretch", "pain_relief", "healing"];

#[derive(Deserialize)]
pub struct PostQuery {
    pub muscle: Option<String>,
    pub tab: Option<String>,
}

#[derive(Deserialize)]
pub struct PostBody {
    pub url: String,
    pub muscle_slug: String,
    pub tab: String,
    pub category: String,
    pub note: Option<String>,
    pub title: Option<String>,
    pub platform: Option<String>,
    pub lang: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct PostJson {
    pub id: String,
    pub url: String,
    pub platform: String,
    pub title: Option<String>,
    pub muscle_slug: String,
    pub tab: String,
    pub category: String,
    pub note: Option<String>,
    pub lang: Option<String>,
    pub submitted_by: Option<String>,
    pub display_name: Option<String>,
    pub status: String,
    pub created_at: String,
    pub reviewed_by: Option<String>,
    pub reviewed_at: Option<String>,
}

pub(crate) type PostRow = (
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
);

pub(crate) const POST_COLUMNS: &str = "p.id, p.url, p.platform, p.title, p.muscle_slug, p.tab, p.category,
     p.note, p.lang, p.submitted_by, u.display_name, p.status, p.created_at,
     p.reviewed_by, p.reviewed_at";

pub(crate) fn from_row(row: PostRow) -> PostJson {
    let (
        id,
        url,
        platform,
        title,
        muscle_slug,
        tab,
        category,
        note,
        lang,
        submitted_by,
        display_name,
        status,
        created_at,
        reviewed_by,
        reviewed_at,
    ) = row;
    PostJson {
        id,
        url,
        platform,
        title,
        muscle_slug,
        tab,
        category,
        note,
        lang,
        submitted_by,
        display_name,
        status,
        created_at,
        reviewed_by,
        reviewed_at,
    }
}

pub(crate) async fn fetch(pool: &AnyPool, id: &str) -> AppResult<Option<PostJson>> {
    let row = sqlx::query_as::<_, PostRow>(&format!(
        "SELECT {POST_COLUMNS}
         FROM social_posts p LEFT JOIN users u ON u.id = p.submitted_by
         WHERE p.id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(from_row))
}

fn limit_exceeded(remaining: i64) -> HttpResponse {
    HttpResponse::TooManyRequests().json(json!({
        "error": "daily post limit reached",
        "remaining": remaining,
    }))
}

fn platform_from_url(url: &str) -> String {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or("link")
        .trim_start_matches("www.")
        .to_ascii_lowercase();

    for name in ["threads.com", "instagram.com", "facebook.com", "x.com", "youtube.com", "tiktok.com"] {
        if host == name || host.ends_with(&format!(".{name}")) {
            return name.trim_end_matches(".com").to_string();
        }
    }
    if host.is_empty() {
        "link".to_string()
    } else {
        host
    }
}

fn clean(option: Option<String>, max: usize) -> Option<String> {
    option
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.len() <= max)
}

pub fn mount(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/posts")
            .route("", web::get().to(list))
            .route("", web::post().to(create)),
    );
}

async fn list(query: web::Query<PostQuery>, pool: web::Data<AnyPool>) -> AppResult<HttpResponse> {
    let muscle = query.muscle.clone().unwrap_or_default();
    let tab = query.tab.clone().unwrap_or_default();
    let rows = sqlx::query_as::<_, PostRow>(&format!(
        "SELECT {POST_COLUMNS}
         FROM social_posts p LEFT JOIN users u ON u.id = p.submitted_by
         WHERE p.status = 'approved'
           AND ($1 = '' OR p.muscle_slug = $2)
           AND ($3 = '' OR p.tab = $4)
         ORDER BY p.created_at DESC"
    ))
    .bind(&muscle)
    .bind(&muscle)
    .bind(&tab)
    .bind(&tab)
    .fetch_all(pool.as_ref())
    .await?;

    let items: Vec<PostJson> = rows.into_iter().map(from_row).collect();
    Ok(HttpResponse::Ok().json(json!({ "items": items })))
}

async fn create(
    user: AuthUser,
    pool: web::Data<AnyPool>,
    body: web::Json<PostBody>,
) -> AppResult<HttpResponse> {
    let url = body.url.trim();
    let muscle_slug = body.muscle_slug.trim();
    let tab = body.tab.trim();
    let category = body.category.trim();

    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(AppError::BadRequest("invalid post URL".into()));
    }
    if url.len() > 2048 {
        return Err(AppError::BadRequest("post URL is too long".into()));
    }
    if muscle_slug.is_empty() || muscle_slug.len() > 200 {
        return Err(AppError::BadRequest("invalid muscle target".into()));
    }
    if !TABS.contains(&tab) {
        return Err(AppError::BadRequest("invalid tab".into()));
    }
    if !CATEGORIES.contains(&category) {
        return Err(AppError::BadRequest("invalid category".into()));
    }
    if body.note.as_deref().unwrap_or("").trim().len() > 500 {
        return Err(AppError::BadRequest("note is too long".into()));
    }

    let (start, end) = auth::hk_day_bounds();
    let used: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social_posts
         WHERE submitted_by = $1 AND created_at >= $2 AND created_at < $3",
    )
    .bind(&user.id)
    .bind(&start)
    .bind(&end)
    .fetch_one(pool.as_ref())
    .await?;
    let remaining = auth::DAILY_POST_LIMIT - used;
    if remaining <= 0 {
        return Ok(limit_exceeded(0));
    }

    let id = Uuid::new_v4().to_string();
    let created_at = auth::now_utc();
    let platform = clean(body.platform.clone(), 40).unwrap_or_else(|| platform_from_url(url));
    let title = clean(body.title.clone(), 200);
    let note = clean(body.note.clone(), 500);
    let lang = clean(body.lang.clone(), 5).unwrap_or_else(|| "en".into());

    sqlx::query(
        "INSERT INTO social_posts
         (id, url, platform, title, muscle_slug, tab, category, note, lang,
          submitted_by, status, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'pending', $11)",
    )
    .bind(&id)
    .bind(url)
    .bind(&platform)
    .bind(&title)
    .bind(muscle_slug)
    .bind(tab)
    .bind(category)
    .bind(&note)
    .bind(&lang)
    .bind(&user.id)
    .bind(&created_at)
    .execute(pool.as_ref())
    .await?;

    let post = PostJson {
        id,
        url: url.to_string(),
        platform,
        title,
        muscle_slug: muscle_slug.to_string(),
        tab: tab.to_string(),
        category: category.to_string(),
        note,
        lang: Some(lang),
        submitted_by: Some(user.id),
        display_name: Some(user.display_name),
        status: "pending".into(),
        created_at,
        reviewed_by: None,
        reviewed_at: None,
    };

    Ok(HttpResponse::Ok().json(json!({
        "post": post,
        "remaining": remaining - 1,
    })))
}
