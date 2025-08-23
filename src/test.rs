use std::{error::Error as StdError, fmt, fs::File, io, sync::Arc};
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorStatus {
    Temporary,
    Permanent,
}
impl fmt::Display for ErrorStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorStatus::Temporary => write!(f, "temporary"),
            ErrorStatus::Permanent => write!(f, "permanent"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ErrorStruct {
    pub message: String,
    pub status: ErrorStatus,
    pub source: Option<Arc<dyn StdError + Send + Sync>>,
}
impl fmt::Display for ErrorStruct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.status)?;
        if let Some(src) = &self.source {
            write!(f, ", source: {}", src)?;
        }
        Ok(())
    }
}
impl StdError for ErrorStruct {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source.as_deref().map(|e| e as _)
    }
}
impl ErrorStruct {
    pub fn new(message: impl Into<String>, status: ErrorStatus) -> Self {
        Self {
            message: message.into(),
            status,
            source: None,
        }
    }
    pub fn with_source<E>(mut self, src: E) -> Self
    where
        E: StdError + Send + Sync + 'static,
    {
        self.source = Some(Arc::new(src));
        self
    }
}

// ---- Example: two layers wrapping an io::Error ----

#[derive(Clone, Debug, Error)]
pub enum Error {
    #[error("{0}")]
    FileError(ErrorStruct),
}

impl From<io::Error> for Error {
    #[track_caller]
    fn from(source: io::Error) -> Self {
        Error::FileError(ErrorStruct {
            message: "errormessagesss".to_string(),
            status: ErrorStatus::Permanent,
            source: Some(Arc::new(source)),
        })
    }
}

fn open_config() -> Result<(), Error> {
    let path = "not_exist_config.toml";
    let file = File::open(path)?;
    println!("Opened file: {:?}", file);
    Ok(())
}

fn main() {
    match open_config() {
        Ok(_) => println!("Config loaded successfully"),
        Err(e) => println!("Custom error triggered: {:?}", e),
    }
}
