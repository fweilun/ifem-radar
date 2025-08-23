pub mod base;
pub mod company;
mod error;

pub use base::{Deletable, Insertable, SelectAll, Updatable};
pub use company::{Company, CompanyRepo};
