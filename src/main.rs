
mod database;
mod models;
mod repositories;

use models::InvestigationData;
use database::DatabaseManager;
use repositories::{Company, CompanyRepo, Insertable};
use serde_json::Value;
use axum::{extract::Multipart, http::StatusCode, routing::{get, post}, Router};
use async_trait::async_trait;
use std::collections::HashMap;
use sqlx::PgPool;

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
    let pool = PgPool::connect(database_url).await.expect("Failed to create pool");
    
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
    manager.insert(investigation_data).await.expect("Insertion error");
}

async fn handle_insert(
    axum::extract::State(pool): axum::extract::State<PgPool>,
    payload: Multipart
) -> Result<axum::Json<serde_json::Value>, StatusCode> {
    // Parse multipart form data
    let mut form_data = HashMap::new();
    let mut multipart = payload;
    
    while let Some(field) = multipart.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
        let name = field.name().unwrap().to_string();
        let value = field.text().await.map_err(|_| StatusCode::BAD_REQUEST)?;
        form_data.insert(name, value);
    }
    
    // Extract company data from form and create Company struct
    let company = Company {
        company_id: form_data.get("company_id").cloned().unwrap_or_default(),
        st_id: form_data.get("st_id").cloned(),
        st_company_name: form_data.get("st_company_name").cloned(),
        company_name: form_data.get("company_name").cloned(),
        contact_wondow: form_data.get("contact_wondow").cloned(),
        contact_phone: form_data.get("contact_phone").cloned(),
        contact_mobile: form_data.get("contact_mobile").cloned(),
        contact_email: form_data.get("contact_email").cloned(),
    };
    
    // Validate required fields
    if company.company_id.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    
    // Use the CompanyRepo to insert the company
    let repo = CompanyRepo;
    let result = repo.insert(&pool, &company).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let response = serde_json::json!({
        "success": true,
        "message": "Company created successfully",
        "company_id": result
    });
    Ok(axum::Json(response))
}
