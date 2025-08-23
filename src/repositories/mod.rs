mod base;
mod company;
mod error;
pub use base::{Deletable, Insertable, SelectAll, Updatable};
pub use company::{Company, CompanyRepo};
pub use error::{ErrorStruct, RadarDatabaseError};
