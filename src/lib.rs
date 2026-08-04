//! src/lib.rs
pub mod configuration;
pub mod routes;
pub mod startup;


use std::net::TcpListener;

use actix_web::{web, App, HttpServer, HttpResponse};
use actix_web::dev::Server;

#[derive(serde::Deserialize)]
struct FormData{
    email: String,
    name: String
}


async fn health_check() -> HttpResponse {
    HttpResponse::Ok().finish()
}


async fn subscribe(_fom: web::Form<FormData>) -> HttpResponse{
    HttpResponse::Ok().finish()
}
pub fn run(listener: TcpListener) -> Result<Server, std::io::Error> {
    let port = listener.local_addr().unwrap().port();
    let server = HttpServer::new(||{
        App::new()
            .route("/health_check", web::get().to(health_check))
            .route("/subscriptions", web::post().to(subscribe))
    }).listen(listener)?
    .run();
    println!("Server running on port {}", port);
    Ok(server)
}