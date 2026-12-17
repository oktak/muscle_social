pub mod admin;
pub mod ai;
pub mod auth;
pub mod comments;
pub mod health;
pub mod posts;

/// Everything lives under /api so the Vite dev proxy and the Pages proxy can forward one prefix.
pub fn mount(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.service(
        actix_web::web::scope("/api")
            .configure(health::mount)
            .configure(auth::mount)
            .configure(comments::mount)
            .configure(posts::mount)
            .configure(admin::mount)
            .configure(ai::mount)
            .route("/usage", actix_web::web::get().to(comments::usage)),
    );
}
