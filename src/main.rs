mod repositories;
use axum::{
    Router,
    extract::{Multipart, State},
    http::StatusCode,
    routing::{get, post},
};
use ifem_radar::backend::IfemRadarBackend;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // Create database connection pool
    let backend = Arc::new(IfemRadarBackend::new().await);

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/insert", post(handle_insert))
        .with_state(backend);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn handle_insert(
    State(backend): State<Arc<IfemRadarBackend>>,
    mut payload: Multipart,
) -> Result<axum::Json<serde_json::Value>, StatusCode> {
    let db_action = backend.from_multipart(&mut payload).await?;
    let result = backend.send(db_action).await;
    Err(StatusCode::BAD_GATEWAY)
}
