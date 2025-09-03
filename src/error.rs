use anyhow;
use axum::http::StatusCode;
use chrono;
use std::fmt;
use std::panic::Location;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct ErrorStruct {
    pub message: String,
    pub status: StatusCode,
    pub source: Option<Arc<anyhow::Error>>,
    pub location: Option<String>,
}

impl ErrorStruct {
    /// Creates a new ErrorStruct with the provided location.
    #[track_caller]
    pub fn new(message: String, status: StatusCode) -> Self {
        let location = Location::caller();
        Self {
            message,
            status,
            source: None,
            location: Some(format!(
                "{}:{}:{}",
                location.file(),
                location.line(),
                location.column()
            )),
        }
    }
}

impl fmt::Display for ErrorStruct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let src = if let Some(ref s) = self.source {
            format!("\nSource: {s:?}")
        } else {
            "".to_string()
        };
        let loc = if let Some(ref l) = self.location {
            format!("\nLocation: {l}")
        } else {
            "".to_string()
        };
        write!(
            f,
            "[{}] {}\nStatus: {}{}{}",
            chrono::Utc::now().to_rfc3339(),
            self.message,
            self.status,
            src,
            loc
        )
    }
}
