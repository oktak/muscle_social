pub mod health;

/// Everything lives under /api so the Vite dev proxy and the Pages proxy can forward one prefix.
pub fn mount(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.service(actix_web::web::scope("/api").configure(health::mount));
}
