use aws_config::BehaviorVersion;
use aws_sdk_s3::Client as S3Client;
use aws_sdk_s3::types::{BucketLocationConstraint, CreateBucketConfiguration};
use aws_sdk_s3::{config::Builder as S3ConfigBuilder, primitives::ByteStream};
use axum::body::Bytes;
use axum::http::StatusCode;
use tracing::{error, info};
use uuid::Uuid;

pub struct ImageStruct {
    pub key: String,
    pub content: Bytes,
}

pub async fn default_s3_client() -> S3Client {
    dotenvy::from_filename(".env").unwrap();
    let config = aws_config::defaults(BehaviorVersion::latest()).load().await;
    S3Client::from_conf(S3ConfigBuilder::from(&config).build())
}

pub async fn ensure_bucket(client: &S3Client, bucket: &str) -> Result<(), StatusCode> {
    let exists = client.head_bucket().bucket(bucket).send().await;
    if exists.is_ok() {
        info!("✅ Bucket already exists: {bucket}");
        return Ok(());
    }

    client
        .create_bucket()
        .bucket(bucket)
        .create_bucket_configuration(
            CreateBucketConfiguration::builder()
                .location_constraint(BucketLocationConstraint::ApNortheast1) // Tokyo region
                .build(),
        )
        .send()
        .await
        .map_err(|e| {
            error!("ensure creating bucket error: {e:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    info!("✅ Bucket created successfully: {bucket}");
    Ok(())
}

pub async fn upload_image(
    field: ImageStruct,
    s3: &S3Client,
    bucket: String,
) -> Result<String, StatusCode> {
    let bucket = bucket.replace('_', "-");
    ensure_bucket(s3, &bucket.clone()).await.map_err(|e| {
        error!("{e:?}");
        StatusCode::BAD_REQUEST
    })?;
    let key = format!("{}-{}", field.key, Uuid::new_v4());
    s3.put_object()
        .bucket(bucket.clone())
        .key(&key)
        .body(ByteStream::from(field.content.to_vec()))
        .send()
        .await
        .map_err(|e| {
            error!("{e:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let path = Some(format!("http://127.0.0.1:9000/{bucket}/{key}"));
    println!("{path:?}");
    path.ok_or(StatusCode::BAD_REQUEST)
}

pub async fn load_image(s3: &S3Client, bucket: String, key: String) -> Result<Bytes, StatusCode> {
    let resp = s3
        .get_object()
        .bucket(bucket)
        .key(key)
        .send()
        .await
        .map_err(|e| {
            error!("load image error: {e:?}");
            StatusCode::NO_CONTENT
        })?;

    let data = resp.body.collect().await.map_err(|e| {
        error!("unknown error: {e:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(data.into_bytes())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::database::ensure_bucket;
    use axum::body::Bytes;
    use std::fs;

    const BUCKET: &str = "test";

    #[tokio::test]
    async fn test_ensure_bucket() {
        dotenvy::from_filename(".env").unwrap();
        let config = aws_config::defaults(BehaviorVersion::latest()).load().await;
        let client = S3Client::from_conf(S3ConfigBuilder::from(&config).build());
        ensure_bucket(&client, "test")
            .await
            .expect("Create bucket fails");
    }

    #[tokio::test]
    async fn test_upload_image() {
        dotenvy::from_filename(".env").unwrap();
        let config = aws_config::defaults(BehaviorVersion::latest()).load().await;
        let s3_client = S3Client::from_conf(
            S3ConfigBuilder::from(&config)
                .force_path_style(true)
                .build(),
        );

        let img_path = "tests/assets/example.png"; // ← 放一張小圖片
        let img_bytes = fs::read(img_path).expect("Failed to read image");
        let content = Bytes::from(img_bytes);

        let image = ImageStruct {
            key: "test-image".to_string(),
            content,
        };

        let result = upload_image(image, &s3_client, BUCKET.to_string())
            .await
            .expect("Upload failed");
        println!("✅ Uploaded: {result}");
    }

    #[tokio::test]
    async fn test_load_image() {
        dotenvy::from_filename(".env").unwrap();
        let config = aws_config::defaults(BehaviorVersion::latest()).load().await;
        let s3_client = S3Client::from_conf(
            S3ConfigBuilder::from(&config)
                .force_path_style(true)
                .build(),
        );
        let key: String = "test-image-a6c6547f-c8a6-43f4-9a65-ecdda35cd20c".to_string();
        load_image(&s3_client, "test".to_string(), key)
            .await
            .expect("Load image fail");
    }
}
