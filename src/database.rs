use crate::models::{InvestigationData, InvestigationStatus};
use aws_config::imds::client;
use axum::extract::connect_info::Connected;
use core::panic;
use tokio_postgres::{Client, Error, NoTls};

const INVESTIGATION_TABLE: &str = "investigate";

async fn create_database() -> Result<(), Error> {
    let (client, _) = tokio_postgres::connect("host=localhost user=postgres", NoTls)
        .await
        .expect("Connection error");
    let query = format!(
        r#"
        CREATE TABLE IF NOT EXISTS {INVESTIGATION_TABLE} (
            id         SERIAL PRIMARY KEY,
            text       TEXT,
            image_url  TEXT
        );
        "#
    );
    match client
        .execute(
            "
            CREATE TABLE IF NOT EXISTS {} (
                id         SERIAL PRIMARY KEY,
                text       TEXT,
                image_url  TEXT
            );
            ",
            &[&(INVESTIGATION_TABLE)],
        )
        .await
    {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

pub struct DatabaseManager {
    client: Option<Client>,
}

impl DatabaseManager {
    pub fn new() -> Self {
        Self { client: None }
    }
    pub async fn connect(&mut self) -> Result<(), Error> {
        let (client, connection) = tokio_postgres::connect("host=localhost user=postgres", NoTls)
            .await
            .expect("Connection error");
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("[postgres connection] error: {e}");
            }
        });
        self.client = Some(client);
        Ok(())
    }
    pub async fn init_database(&mut self) -> Result<u64, Error> {
        let query = format!(
            "CREATE TABLE IF NOT EXISTS {} (
                id SERIAL PRIMARY KEY,
                text TEXT,
                image_url TEXT
            );",
            INVESTIGATION_TABLE
        );
        let client = self.client.as_mut().expect("Client not connected");
        client.execute(&query, &[]).await
    }

    pub async fn insert(&mut self, investigation_data: InvestigationData) -> Result<u64, Error> {
        let sql = format!("INSERT INTO {INVESTIGATION_TABLE} (text, image_url) VALUES ($1, $2);");
        let text = investigation_data.texts.iter().next().unwrap().1;
        let image_url = investigation_data.images.iter().next().unwrap().1;
        self.client
            .as_mut()
            .unwrap()
            .execute(&sql, &[text, image_url])
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    #[tokio::test]
    async fn test_database_basic_operations() {
        let mut manager = DatabaseManager::new();
        manager.connect().await.expect("Connection error");
        manager.init_database().await.expect("Init database error");
        let mut texts = HashMap::new();
        let mut images = HashMap::new();
        texts.insert("testkey".to_string(), "testvalue".to_string());
        images.insert("testkey2".to_string(), "testvalue2".to_string());
        manager
            .insert(InvestigationData::new(123, texts, images))
            .await
            .expect("Insert error");
    }
}
