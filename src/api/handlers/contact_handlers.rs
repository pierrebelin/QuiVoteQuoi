use axum::Json;
use serde::Serialize;

use crate::config;

#[derive(Serialize)]
pub struct ContactResponse {
    pub email: Option<String>,
}

pub async fn get_contact() -> Json<ContactResponse> {
    Json(ContactResponse {
        email: config::contact_email(),
    })
}
