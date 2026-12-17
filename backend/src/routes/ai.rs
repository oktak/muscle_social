use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::AnyPool;

use crate::auth::{AuthUser, RateLimiter};
use crate::config::Config;
use crate::error::{AppError, AppResult};

#[derive(Deserialize)]
pub struct DetectBody {
    pub url: String,
    pub text: Option<String>,
}

#[derive(Serialize)]
pub struct DetectResult {
    pub muscle_slug: Option<String>,
    pub tab: Option<String>,
    pub category: Option<String>,
    pub title: Option<String>,
    pub image: Option<String>,
    pub confidence: f64,
}

#[derive(Deserialize)]
struct OgData {
    title: Option<String>,
    description: Option<String>,
    image: Option<String>,
}

pub fn mount(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/ai").route("/detect", web::post().to(detect)));
}

fn check_rate(limiter: &RateLimiter, user_id: &str) -> AppResult<()> {
    let key = format!("ai:{user_id}");
    limiter.check(&key, 10, std::time::Duration::from_secs(3600))
}

fn clean_text(s: &str, max: usize) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

fn extract_meta(html: &str, key: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let needle = key.to_ascii_lowercase();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find("<meta") {
        let i = pos + i;
        let end = lower[i..].find('>').map(|e| i + e + 1).unwrap_or(lower.len());
        let tag = &html[i..end];
        let tag_lower = &lower[i..end];
        let has_key = tag_lower.contains(&format!("property=\"{needle}\""))
            || tag_lower.contains(&format!("property='{needle}'"))
            || tag_lower.contains(&format!("name=\"{needle}\""))
            || tag_lower.contains(&format!("name='{needle}'"));
        if has_key {
            for attr in ["content=\"", "content='"] {
                if let Some(c) = tag_lower.find(attr) {
                    let start = c + attr.len();
                    let quote = if attr.ends_with('"') { '"' } else { '\'' };
                    if let Some(rest) = tag[start..].find(quote) {
                        let val = html[i + start..i + start + rest].trim().to_string();
                        if !val.is_empty() {
                            return Some(val);
                        }
                    }
                }
            }
        }
        pos = end;
        if pos >= lower.len() { break; }
    }
    None
}

fn extract_title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let after = lower[start..].find('>')? + start + 1;
    let end = lower[after..].find("</title>")? + after;
    let t = html[after..end].trim();
    if t.is_empty() { None } else { Some(t.to_string()) }
}

async fn fetch_og(url: &str) -> OgData {
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent("muscle-social-bot/1.0")
        .build()
    {
        Ok(c) => c,
        Err(_) => return OgData { title: None, description: None, image: None },
    };
    let res = match client.get(url).send().await {
        Ok(r) => r,
        Err(_) => return OgData { title: None, description: None, image: None },
    };
    let text = match res.text().await {
        Ok(t) => t,
        Err(_) => return OgData { title: None, description: None, image: None },
    };
    let html: String = text.chars().take(120_000).collect();
    let title = extract_meta(&html, "og:title")
        .or_else(|| extract_meta(&html, "twitter:title"))
        .or_else(|| extract_title(&html))
        .map(|s| clean_text(&s, 200));
    let description = extract_meta(&html, "og:description")
        .or_else(|| extract_meta(&html, "description"))
        .or_else(|| extract_meta(&html, "twitter:description"))
        .map(|s| clean_text(&s, 500));
    let image = extract_meta(&html, "og:image").or_else(|| extract_meta(&html, "twitter:image"));
    OgData { title, description, image }
}

fn muscle_catalog_prompt() -> String {
    let data: serde_json::Value = serde_json::from_str(include_str!("../../../shared/muscles.json"))
        .unwrap_or_else(|_| json!({"muscles":[]}));
    let mut lines = Vec::new();
    if let Some(arr) = data.get("muscles").and_then(|v| v.as_array()) {
        for m in arr {
            let slug = m.get("slug").and_then(|v| v.as_str()).unwrap_or("");
            let en = m.get("name").and_then(|n| n.get("en")).and_then(|v| v.as_str()).unwrap_or("");
            let zh = m.get("name").and_then(|n| n.get("zh")).and_then(|v| v.as_str()).unwrap_or("");
            let region = m.get("region").and_then(|v| v.as_str()).unwrap_or("");
            lines.push(format!("- {slug} | en: {en} | zh: {zh} | region: {region}"));
        }
    }
    lines.join("\n")
}

async fn call_deepseek(cfg: &Config, api_key: &str, url: &str, og: &OgData, extra: Option<&str>) -> AppResult<DetectResult> {
    let catalog = muscle_catalog_prompt();
    let text = format!(
        "URL: {url}\nTitle: {}\nDescription: {}\nUser note: {}",
        og.title.clone().unwrap_or_default(),
        og.description.clone().unwrap_or_default(),
        extra.unwrap_or("")
    );
    let prompt = format!(
        "You classify a social post about muscles or tendons.\nChoose the best matching muscle_slug from this list, or null if none fits:\n{catalog}\n\nTabs (pick one): myth, misinfo, effective\nCategories (pick one): training, stretch, pain_relief, healing\n\nReturn ONLY JSON with keys: muscle_slug, tab, category, title, confidence.\nconfidence is a number from 0 to 1.\ntitle should be a short clean title.\n\nPost:\n{text}"
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| AppError::Internal(format!("http client error: {e}")))?;

    let res = client
        .post(&cfg.deepseek_api_url)
        .bearer_auth(api_key)
        .json(&json!({
            "model": cfg.deepseek_model,
            "temperature": 0.1,
            "response_format": {"type":"json_object"},
            "messages": [
                {"role":"system","content":"You return only valid JSON."},
                {"role":"user","content": prompt}
            ]
        }))
        .send()
        .await
        .map_err(|e| AppError::ServiceUnavailable(format!("ai request failed: {e}")))?;

    let status = res.status();
    let body: serde_json::Value = res
        .json()
        .await
        .map_err(|e| AppError::ServiceUnavailable(format!("bad ai response: {e}")))?;
    if !status.is_success() {
        return Err(AppError::ServiceUnavailable("ai provider error".into()));
    }

    let content = body
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .unwrap_or("{}");
    let parsed: serde_json::Value = serde_json::from_str(content).unwrap_or_else(|_| json!({}));

    let muscle_slug = parsed.get("muscle_slug").and_then(|v| v.as_str()).map(|s| s.to_string()).filter(|s| !s.is_empty());
    let tab = parsed.get("tab").and_then(|v| v.as_str()).map(|s| s.to_string()).filter(|s| ["myth","misinfo","effective"].contains(&s.as_str()));
    let category = parsed.get("category").and_then(|v| v.as_str()).map(|s| s.to_string()).filter(|s| ["training","stretch","pain_relief","healing"].contains(&s.as_str()));
    let title = parsed.get("title").and_then(|v| v.as_str()).map(|s| clean_text(s, 200)).filter(|s| !s.is_empty()).or_else(|| og.title.clone());
    let confidence = parsed.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.0).clamp(0.0, 1.0);

    Ok(DetectResult {
        muscle_slug,
        tab,
        category,
        title,
        image: og.image.clone(),
        confidence,
    })
}

async fn detect(
    _req: HttpRequest,
    user: AuthUser,
    cfg: web::Data<Config>,
    limiter: web::Data<RateLimiter>,
    _pool: web::Data<AnyPool>,
    body: web::Json<DetectBody>,
) -> AppResult<HttpResponse> {
    check_rate(&limiter, &user.id)?;
    let Some(api_key) = cfg.deepseek_api_key.clone() else {
        return Err(AppError::ServiceUnavailable("auto-detect is not configured".into()));
    };
    let url = body.url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(AppError::BadRequest("invalid URL".into()));
    }
    let og = fetch_og(url).await;
    let mut result = call_deepseek(&cfg, &api_key, url, &og, body.text.as_deref()).await?;
    if result.title.is_none() { result.title = og.title.clone(); }
    if result.image.is_none() { result.image = og.image.clone(); }
    Ok(HttpResponse::Ok().json(result))
}
