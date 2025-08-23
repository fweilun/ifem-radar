use axum::extract::Multipart;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;

pub enum InvestigationStatus {
    Default,
}

pub struct InvestigationData {
    pub(crate) id: usize,
    pub(crate) status: InvestigationStatus,
    pub(crate) texts: HashMap<String, String>,
    pub(crate) images: HashMap<String, String>,
}

impl InvestigationData {
    pub fn new(id: usize, texts: HashMap<String, String>, images: HashMap<String, String>) -> Self {
        Self {
            id,
            status: InvestigationStatus::Default,
            texts,
            images,
        }
    }
    pub(crate) async fn from_multipart(mut source: Multipart) -> Self {
        let mut texts = HashMap::new();
        let mut images = HashMap::new();
        while let Some(field) = source.next_field().await.unwrap() {
            let name = field.name().unwrap().to_string();
            if name.contains("image") {
                images.insert(name, field.text().await.unwrap());
            } else {
                // currently, else stands for text
                texts.insert(name, field.text().await.unwrap());
            }
        }
        return InvestigationData::new(0, texts, images);
    }
}
