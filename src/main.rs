mod repositories;
use axum::middleware::from_fn;
use axum::{
    Json, Router,
    extract::{Multipart, State},
    http::StatusCode,
    routing::{get, post},
};
use ifem_radar::auth::require_bearer;
use ifem_radar::backend::IfemRadarBackend;
use serde_json::{Value, json};
use std::sync::Arc;
use tracing_appender::rolling;
use tracing_subscriber::fmt;
#[tokio::main]
async fn main() {
    let file_appender = rolling::never("logs", "ifem.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    fmt()
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    // Create database connection pool
    let backend = Arc::new(IfemRadarBackend::new().await);

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route(
            "/insert",
            post(handle_insert).route_layer(from_fn(require_bearer)),
        )
        .route(
            "/load",
            post(handle_load).route_layer(from_fn(require_bearer)),
        )
        .with_state(backend);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn handle_insert(
    State(backend): State<Arc<IfemRadarBackend>>,
    mut payload: Multipart,
) -> Result<axum::Json<Value>, StatusCode> {
    let db_action = backend.from_multipart(&mut payload).await?;
    backend.send(db_action).await?;

    Ok(Json(json!({
        "status": "success",
        "message": "Data inserted successfully"
    })))
}

async fn handle_load(
    State(backend): State<Arc<IfemRadarBackend>>,
    mut payload: Multipart,
) -> Result<axum::Json<Value>, StatusCode> {
    let db_action = backend.from_multipart(&mut payload).await?;
    backend.send(db_action).await?;

    Ok(Json(json!({
        "status": "success",
        "message": "Data inserted successfully"
    })))
}
