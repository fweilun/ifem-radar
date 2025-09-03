use axum::{
    http::{Request, StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::Response,
};
use tracing::error;

pub async fn require_bearer(
    req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token = header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if token != "secret-banana-cat" && token != "secret-pumpkin-elephant" {
        error!("auth token fail");
        return Err(StatusCode::UNAUTHORIZED);
    }

    Ok(next.run(req).await)
}
