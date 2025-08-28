mod repositories;
use std::collections::HashMap;

use axum::{
    Router,
    extract::Multipart,
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Action {
    Insert,
    Update,
    Delete,
}

#[derive(Debug, Deserialize)]
pub struct DbAction {
    pub table: String,
    pub action: Action,
    pub data: HashMap<String, String>,
    pub images: Option<Value>,
}

struct IfemRadarBackend;

impl IfemRadarBackend {
    fn new() -> Self {
        Self
    }

    async fn from_multipart(payload: &mut Multipart) -> Result<DbAction, StatusCode> {
        let mut data = HashMap::new();
        while let Some(field) = payload
            .next_field()
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?
        {
            let k = field.name().unwrap().to_string();
            let v = field.text().await.map_err(|_| StatusCode::BAD_REQUEST)?;
            data.insert(k, v);
        }
        let table = data.remove("table_name").ok_or(StatusCode::BAD_REQUEST)?;
        Ok(DbAction {
            table,
            action: Action::Insert,
            data,
            images: Some(json!("")),
        })
    }

    pub async fn send(pool: &PgPool, action: DbAction) -> Result<(), StatusCode> {
        let keys: Vec<&str> = action.data.keys().map(|k| k.as_str()).collect();
        let vals: Vec<String> = action
            .data
            .values()
            .map(|v| v.as_str().to_string())
            .collect();
        if let Action::Insert = action.action {
            let placeholders: Vec<String> = (1..=vals.len()).map(|i| format!("${i}")).collect();
            let sql = format!(
                "INSERT INTO {} ({}) VALUES ({});",
                action.table,
                keys.join(","),
                placeholders.join(",")
            );
            println!("[SQL] {sql}");
            let mut q = sqlx::query(&sql);
            for v in vals {
                q = q.bind(v);
            }
            q.execute(pool).await.map_err(|e| {
                println!("{e}");
                StatusCode::BAD_REQUEST
            })?;
        }
        Ok(())
    }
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
        .route("/insert", post(handle_insert))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server listening on http://0.0.0.0:3000"); // 啟動訊息
    axum::serve(listener, app).await.unwrap();
}

async fn handle_insert(
    axum::extract::State(pool): axum::extract::State<PgPool>,
    mut payload: Multipart,
) -> Result<axum::Json<serde_json::Value>, StatusCode> {
    let db_action = IfemRadarBackend::from_multipart(&mut payload).await?;
    let result = IfemRadarBackend::send(&pool, db_action).await;
    println!("[RESULT] {result:?}");
    Err(StatusCode::BAD_GATEWAY)
}
