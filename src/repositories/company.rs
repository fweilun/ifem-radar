use super::base::FromMultipart;
use crate::impl_crud_for;
use axum::{extract::Multipart, http::StatusCode};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;

#[derive(Debug, Default, FromRow, Serialize, Deserialize)]
pub struct Company {
    pub company_id: String, // PK
    pub st_id: Option<String>,
    pub st_company_name: Option<String>,
    pub company_name: Option<String>,
    pub contact_wondow: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_mobile: Option<String>,
    pub contact_email: Option<String>,
}

pub struct CompanyRepo;

impl Company {
    pub async fn from_multipart(payload: &mut Multipart) -> Result<Self, StatusCode> {
        let mut form_data = HashMap::new();

        while let Some(field) = payload
            .next_field()
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?
        {
            let name = field.name().unwrap().to_string();
            let value = field.text().await.map_err(|_| StatusCode::BAD_REQUEST)?;
            form_data.insert(name, value);
        }

        let company = Company {
            company_id: form_data.remove("company_id").unwrap_or_default(),
            st_id: form_data.remove("st_id"),
            st_company_name: form_data.remove("st_company_name"),
            company_name: form_data.remove("company_name"),
            contact_wondow: form_data.remove("contact_wondow"),
            contact_phone: form_data.remove("contact_phone"),
            contact_mobile: form_data.remove("contact_mobile"),
            contact_email: form_data.remove("contact_email"),
        };
        Ok(company)
    }
}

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
