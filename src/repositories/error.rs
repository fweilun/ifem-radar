#![allow(unused)]

use anyhow::Error as AnyError; // anyhow::Error
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug)]
pub struct ErrorStruct {
    pub status_code: usize,
    pub message: String,
    pub source: Option<Arc<AnyError>>, // 可選的原始錯誤
}

#[derive(Debug, Error)]
pub enum RadarDatabaseError {
    #[error("Invalid key: {0:?}")]
    InvalidKey(ErrorStruct),

    #[error("Unique constraint violation: {0:?}")]
    UniqueViolation(ErrorStruct),

    #[error("Foreign key violation: {0:?}")]
    ForeignKeyViolation(ErrorStruct),

    #[error("Database connection error: {0:?}")]
    ConnectionError(ErrorStruct),

    #[error("Unknown database error: {0:?}")]
    Unknown(ErrorStruct),
}
