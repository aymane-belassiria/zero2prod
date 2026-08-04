use actix_web::{web, HttpResponse};

#[derive(serde::Deserialize)]
pub struct FormData{
    #[allow(dead_code)]
    email: String,
    #[allow(dead_code)]
    name: String
}

pub async fn subscribe(_fom: web::Form<FormData>) -> HttpResponse{
    HttpResponse::Ok().finish()
}