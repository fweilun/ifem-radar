mod data_utils;
mod db;
use axum::{
    Json, Router,
    extract::{Multipart, Path},
    routing::{get, post},
};
use data_utils::DataPack;
use serde::Deserialize;

struct AppState {}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/upload", post(upload));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server listening on http://0.0.0.0:3000"); // 啟動訊息
    axum::serve(listener, app).await.unwrap();
}

async fn upload(mut payload: Multipart) {
    let datapack = DataPack::from_multipart(payload);
}

#[derive(Debug, Deserialize)]
struct UploadDataPayload {
    x: String,
    y: String,
}
