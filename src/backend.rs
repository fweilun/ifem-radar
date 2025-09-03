use crate::database::{ImageStruct, load_image, upload_image};
use aws_config::BehaviorVersion;
use aws_sdk_s3::Client as S3Client;
use aws_sdk_s3::config::Builder as S3ConfigBuilder;
use axum::{body::Bytes, extract::Multipart, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Execute, PgPool, Pool, Postgres, QueryBuilder};
use std::collections::HashMap;
use std::env;
use tracing::{error, info};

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
}

fn should_upload(input: String) -> bool {
    input.contains("image")
}

#[derive(Deserialize)]
pub struct ReadQuery {
    pub table: String,
    pub cross_pipe_id: Option<String>,
    pub id: Option<String>,
}

#[derive(Deserialize)]
pub struct ImageQuery {
    pub table: String,
    pub uri: String,
}

pub struct IfemRadarBackend {
    psql_pool: Pool<Postgres>,
    s3_client: S3Client,
}

impl IfemRadarBackend {
    pub async fn new() -> Self {
        dotenvy::from_filename(".env").unwrap();
        let config = aws_config::defaults(BehaviorVersion::latest()).load().await;
        let s3_client = S3Client::from_conf(S3ConfigBuilder::from(&config).build());
        let database_url = env::var("DATABASE_URL").expect(".env PSQL_DATABASE_URL not set");
        println!("database url: {database_url}");
        let psql_pool = PgPool::connect(&database_url)
            .await
            .expect("Failed to create pool");
        Self {
            psql_pool,
            s3_client,
        }
    }

    pub async fn from_multipart(&self, payload: &mut Multipart) -> Result<DbAction, StatusCode> {
        let mut data: HashMap<String, String> = HashMap::new();
        while let Some(field) = payload.next_field().await.map_err(|e| {
            error!("parse error: {e:?}");
            StatusCode::BAD_REQUEST
        })? {
            let k = field.name().unwrap().to_string();

            let v: String = if should_upload(k.clone()) {
                let bucket = data
                    .get("table_name")
                    .ok_or(StatusCode::BAD_REQUEST)?
                    .clone();
                let content = field.bytes().await.map_err(|e| {
                    error!("parse error: {e:?}");
                    StatusCode::BAD_REQUEST
                })?;
                upload_image(
                    ImageStruct {
                        key: k.clone(),
                        content,
                    },
                    &self.s3_client,
                    bucket,
                )
                .await?
            } else {
                field.text().await.map_err(|e| {
                    error!("parse error: {e:?}");
                    StatusCode::BAD_REQUEST
                })?
            };
            data.insert(k, v);
        }

        let table = data.remove("table_name").ok_or(StatusCode::BAD_REQUEST)?;
        Ok(DbAction {
            table,
            action: Action::Insert,
            data,
        })
    }

    pub async fn from_read_query(&self, query: ReadQuery) -> Result<Value, StatusCode> {
        const ALLOWED: &[&str] = &[
            "single_pipe_info",
            "cross_pipe_info",
            "single_pipe_investigate",
        ];
        if !ALLOWED.contains(&query.table.as_str()) {
            return Err(StatusCode::BAD_REQUEST);
        }

        let mut qb = QueryBuilder::<Postgres>::new(
            "SELECT to_jsonb(t) \
            FROM (SELECT * FROM ",
        );
        qb.push(query.table.as_str());
        qb.push(" WHERE TRUE");

        if let Some(ref x) = query.cross_pipe_id {
            qb.push(" AND cross_pipe_id = ");
            qb.push_bind(x);
        }
        if let Some(ref id) = query.id {
            qb.push(" AND id = ");
            qb.push_bind(id);
        }
        qb.push(") t;");

        let query = qb.build_query_scalar();
        tracing::info!("[SQL] {}", query.sql());

        let rows: Vec<Value> = query.fetch_all(&self.psql_pool).await.map_err(|e| {
            tracing::error!("read failed: {e:?}");
            StatusCode::BAD_REQUEST
        })?;

        Ok(json!({ "status": "success", "data": rows }))
    }

    pub async fn send(&self, action: DbAction) -> Result<(), StatusCode> {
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
            info!("[SQL] {sql}");
            let mut q = sqlx::query(&sql);
            for v in vals {
                q = q.bind(v);
            }
            q.execute(&self.psql_pool).await.map_err(|e| {
                error!("send execute sql fail{e:?}");
                StatusCode::BAD_REQUEST
            })?;
        }
        Ok(())
    }

    pub async fn load_image(&self, query: ImageQuery) -> Result<Bytes, StatusCode> {
        load_image(&self.s3_client, query.table, query.uri).await
    }
}
