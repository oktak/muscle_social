use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use sqlx::AnyPool;

use crate::auth::{self, RequireAdmin};
use crate::error::{AppError, AppResult};
use crate::routes::posts::{self, from_row, PostRow, POST_COLUMNS};

#[derive(Deserialize)]
pub struct AdminQuery {
    pub status: Option<String>,
}

#[derive(Deserialize)]
pub struct IdParam {
    pub id: String,
}

#[derive(Deserialize)]
pub struct ReviewBody {
    pub action: String,
}

pub fn mount(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .route("/posts", web::get().to(queue))
            .route("/posts/{id}/review", web::post().to(review)),
    );
}

async fn queue(
    _admin: RequireAdmin,
    query: web::Query<AdminQuery>,
    pool: web::Data<AnyPool>,
) -> AppResult<HttpResponse> {
    let status = query.status.clone().unwrap_or_else(|| "pending".into());
    if !["pending", "approved", "rejected", "all"].contains(&status.as_str()) {
        return Err(AppError::BadRequest("invalid status filter".into()));
    }

    let rows = sqlx::query_as::<_, PostRow>(&format!(
        "SELECT {POST_COLUMNS}
         FROM social_posts p LEFT JOIN users u ON u.id = p.submitted_by
         WHERE ($1 = 'all' OR p.status = $2)
         ORDER BY p.created_at DESC"
    ))
    .bind(&status)
    .bind(&status)
    .fetch_all(pool.as_ref())
    .await?;

    let items: Vec<_> = rows.into_iter().map(from_row).collect();
    Ok(HttpResponse::Ok().json(json!({ "items": items })))
}

async fn review(
    admin: RequireAdmin,
    path: web::Path<IdParam>,
    body: web::Json<ReviewBody>,
    pool: web::Data<AnyPool>,
) -> AppResult<HttpResponse> {
    let action = body.action.trim();
    if action != "approve" && action != "reject" {
        return Err(AppError::BadRequest("invalid review action".into()));
    }

    let current: Option<String> = sqlx::query_scalar("SELECT status FROM social_posts WHERE id = $1")
        .bind(&path.id)
        .fetch_optional(pool.as_ref())
        .await?;
    match current {
        None => return Err(AppError::NotFound("post not found".into())),
        Some(status) if status != "pending" => {
            return Err(AppError::Conflict("post already reviewed".into()))
        }
        Some(_) => {}
    }

    let status = if action == "approve" {
        "approved"
    } else {
        "rejected"
    };
    let reviewed_at = auth::now_utc();

    sqlx::query("UPDATE social_posts SET status = $1, reviewed_by = $2, reviewed_at = $3 WHERE id = $4")
        .bind(status)
        .bind(&admin.0.id)
        .bind(&reviewed_at)
        .bind(&path.id)
        .execute(pool.as_ref())
        .await?;

    let post = posts::fetch(pool.as_ref(), &path.id)
        .await?
        .ok_or_else(|| AppError::NotFound("post not found".into()))?;
    Ok(HttpResponse::Ok().json(json!({ "post": post })))
}
