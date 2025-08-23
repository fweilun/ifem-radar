use sqlx::FromRow;
use serde::{Serialize, Deserialize};
use crate::impl_crud_for;

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct Company {
    pub company_id: String,                 // PK
    pub st_id: Option<String>,
    pub st_company_name: Option<String>,
    pub company_name: Option<String>,
    pub contact_wondow: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_mobile: Option<String>,
    pub contact_email: Option<String>,
}

pub struct CompanyRepo;


impl_crud_for! {
    repo: CompanyRepo,
    table: "company",
    pk: company_id: String,
    model: Company {
        st_id,
        st_company_name,
        company_name,
        contact_wondow,
        contact_phone,
        contact_mobile,
        contact_email
    }
}