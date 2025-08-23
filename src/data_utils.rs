use std::collections::HashMap;
use axum::extract::Multipart;

pub enum ProgressStage {
    Default,
}

pub struct DataPack {
    pub(crate) id: usize,
    pub(crate) stage: ProgressStage,
    pub(crate) texts: HashMap<String, String>,
    pub(crate) images: HashMap<String, String>,
}

impl DataPack {
    pub fn new(id:usize, texts: HashMap<String, String>, images: HashMap<String, String>) -> Self {
        Self {
            id,
            stage: ProgressStage::Default,
            texts,
            images,
        }
    }
    pub(crate) async fn from_multipart(mut source: Multipart) -> Self {
        let mut texts = HashMap::new();
        let mut images = HashMap::new();
        while let Some(field) = source.next_field().await.unwrap() {
            let name = field.name().unwrap().to_string();
            if name.contains("image"){
                images.insert(name, field.text().await.unwrap());
            }else { // currently, else stands for text
                texts.insert(name, field.text().await.unwrap());
            }
        }
        return DataPack::new(0,texts, images);
    }
}