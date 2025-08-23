use core::panic;
use crate::data_utils::{DataPack, ProgressStage};
use aws_config::imds::client;
use axum::extract::connect_info::Connected;
// use postgres::{error, Client, Error, NoTls};
use tokio_postgres::{NoTls, Client, Error};

const TABLE_NAME: &str = "investigate";

async fn create_database() -> Result<(),Error>{
    let (client, _) = tokio_postgres::connect("host=localhost user=postgres", NoTls).await.expect("Connection error");
    let query = format!(
        r#"
        CREATE TABLE IF NOT EXISTS {TABLE_NAME} (
            id         SERIAL PRIMARY KEY,
            text       TEXT,
            image_url  TEXT
        );
        "#
    );
    match client.execute("
            CREATE TABLE IF NOT EXISTS {} (
                id         SERIAL PRIMARY KEY,
                text       TEXT,
                image_url  TEXT
            );
            ", &[&(TABLE_NAME)]).await{
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

pub struct PsqlManager {
    client: Option<Client>,
}

impl PsqlManager {
    pub fn new() -> Self {
        Self { client: None }
    }
    pub async fn connect(&mut self) -> Result<(), Error>{
        let (client, connection) = tokio_postgres::connect("host=localhost user=postgres", NoTls).await.expect("Connection error");
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("[postgres connection] error: {e}");
            }
        });
        self.client = Some(client);
        Ok(())
    }
    pub async fn init_database(&mut self) -> Result<u64, Error>{
        let query = format!(
            "CREATE TABLE IF NOT EXISTS {} (
                id SERIAL PRIMARY KEY,
                text TEXT,
                image_url TEXT
            );",
            TABLE_NAME
        );
        let client = self.client.as_mut().expect("Client not connected");
        client.execute(&query, &[]).await
    }

    pub async fn insert(&mut self, datapack: DataPack) -> Result<u64, Error> {
        let sql = format!("INSERT INTO {TABLE_NAME} (text, image_url) VALUES ($1, $2);");
        let text = datapack.texts.iter().next().unwrap().1;
        let imageurl = datapack.images.iter().next().unwrap().1;
        println!("{text}");
        println!("{imageurl}");
        self.client.as_mut().unwrap().execute(&sql, 
            &[text, imageurl]
        ).await
    }
}





#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    #[tokio::test]
    async fn test_tablebase_basic_operations() {
        let mut manager = PsqlManager::new();
        manager.connect().await.expect("Connection error");
        manager.init_database().await.expect("Init database error");
        let mut texts = HashMap::new();
        let mut images = HashMap::new();
        texts.insert("testkey".to_string(), "testvalue".to_string());
        images.insert("testkey2".to_string(), "testvalue2".to_string());
        manager.insert(DataPack::new(123,texts,images)).await.expect("Insert error");
    }
}