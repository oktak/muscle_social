use actix_cors::Cors;
use actix_web::http::header;

pub fn build(origins: &[String]) -> Cors {
    let mut cors = Cors::default();
    for origin in origins {
        cors = cors.allowed_origin(origin);
    }
    cors.allowed_methods(["GET", "POST", "DELETE", "OPTIONS"])
        .allowed_headers([header::CONTENT_TYPE, header::COOKIE])
        .supports_credentials()
        .max_age(3600)
}
