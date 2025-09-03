mod repositories;
use axum::body::Bytes;
use axum::middleware::from_fn;
use axum::{
    Json, Router,
    extract::{Multipart, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use ifem_radar::auth::require_bearer;
use ifem_radar::backend::IfemRadarBackend;
use ifem_radar::backend::{ImageQuery, ReadQuery};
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
        .route("/query", get(handle_read))
        .route("/images", get(handle_load_image))
        .route(
            "/insert",
            post(handle_insert).route_layer(from_fn(require_bearer)),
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

pub async fn handle_read(
    State(backend): State<Arc<IfemRadarBackend>>,
    Query(q): Query<ReadQuery>,
) -> Result<Json<Value>, StatusCode> {
    let rows = backend.from_read_query(q).await?;

    Ok(Json(json!({
        "status": "success",
        "data": rows
    })))
}

pub async fn handle_load_image(
    State(backend): State<Arc<IfemRadarBackend>>,
    Query(mut q): Query<ImageQuery>,
) -> Result<Bytes, StatusCode> {
    // we use table.replace() as bucket name
    q.table = q.table.replace("_", "-");
    backend.load_image(q).await
}
