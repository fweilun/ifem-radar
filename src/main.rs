mod database;
mod models;
mod repositories;

use async_trait::async_trait;
use axum::{
    Router,
    extract::Multipart,
    http::StatusCode,
    routing::{get, post},
};
use database::DatabaseManager;
use models::InvestigationData;
use repositories::{Company, CompanyRepo, Insertable};
use serde_json::Value;
use sqlx::PgPool;
use std::collections::HashMap;

pub struct CrudRequest {
    pub table: String,
    pub action: String,
    pub id: String,
    pub data: Option<Value>,
}

#[async_trait::async_trait]
pub trait UploadApplier {
    async fn apply_upload(
        &self,
        pool: &sqlx::PgPool,
        action: &str,
        id: Option<i64>,
        data: Option<&serde_json::Value>,
    ) -> Result<serde_json::Value, sqlx::Error>;
}

#[tokio::main]
async fn main() {
    // Create database connection pool
    let database_url = "postgresql://postgres@localhost/ifem-db";
    let pool = PgPool::connect(database_url)
        .await
        .expect("Failed to create pool");

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/upload", post(upload))
        .route("/insert", post(handle_insert))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server listening on http://0.0.0.0:3000"); // 啟動訊息
    axum::serve(listener, app).await.unwrap();
}

async fn upload(payload: Multipart) {
    let mut manager = DatabaseManager::new();
    manager.connect().await.expect("Connection error");
    let investigation_data = InvestigationData::from_multipart(payload).await;
    manager
        .insert(investigation_data)
        .await
        .expect("Insertion error");
}

async fn handle_insert(
    axum::extract::State(pool): axum::extract::State<PgPool>,
    mut payload: Multipart,
) -> Result<axum::Json<serde_json::Value>, StatusCode> {
    let company = Company::from_multipart(&mut payload)
        .await
        .expect("Company parse error");

    if company.company_id.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let repo = CompanyRepo;
    let result = repo
        .insert(&pool, &company)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = serde_json::json!({
        "success": true,
        "message": "Company created successfully",
        "company_id": result
    });
    Ok(axum::Json(response))
}
