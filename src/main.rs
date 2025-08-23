
mod db;
mod data_utils;
use data_utils::DataPack;
use db::PsqlManager;
use axum::{Router,
    extract::Multipart,
    routing::{get, post},
};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/upload", post(upload));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server listening on http://0.0.0.0:3000"); // 啟動訊息
    axum::serve(listener, app).await.unwrap();
}

async fn upload(payload: Multipart) {
    let mut manager = PsqlManager::new();
    manager.connect().await.expect("Connection error");
    let datapack = DataPack::from_multipart(payload).await;
    manager.insert(datapack).await.expect("Insertion error");
}
