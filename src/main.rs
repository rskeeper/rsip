use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get, routes, web};
use geoip::geoip;
use ip::ip::{_version, ip, ip_info, ip6_info};
use std::collections::HashMap;
use std::net::IpAddr;

const _VERSION_: &'static str = "v1.0.1";

#[actix_web::main] // or #[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("AfxIP starting...");

    HttpServer::new(|| {
        App::new() //
            .service(_version) //
            .service(ip) //
            .service(ip_info) //
            .service(ip6_info) //
    })
    .bind(("0.0.0.0", 11089))?
    .run()
    .await
}
