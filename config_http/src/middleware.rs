use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
    http::StatusCode,
};

pub async fn api_key_auth(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {

    let api_key = req
        .headers()
        .get("x-api-key")
        .and_then(|v| v.to_str().ok());

    match api_key {
        Some("ADMIN_SECRET") => {
            Ok(next.run(req).await)
        }
        _ => Err(StatusCode::UNAUTHORIZED)
    }
}