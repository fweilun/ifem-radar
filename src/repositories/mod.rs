mod base;
mod company;

pub use company::{Company, CompanyRepo};
pub use base::{Insertable, Updatable, Deletable, SelectAll};