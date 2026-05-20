use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get, routes, web};
use geoip::geoip;
use std::collections::HashMap;
use std::net::IpAddr;

pub mod ip {
    const _VERSION_: &'static str = "v1.0.1";

    #[get("/ip")]
    async fn ip(_req: HttpRequest) -> Result<HttpResponse, actix_web::Error> {
        let _ip = _req
            .headers()
            .get("x-forwarded-for")
            .and_then(|value| value.to_str().ok())
            .and_then(|xff| {
                xff.split(',')
                    .map(|s| s.trim())
                    .find(|s| !s.eq_ignore_ascii_case("unknown"))
                    .and_then(|s| s.parse::<IpAddr>().ok())
            })
            .unwrap_or_else(|| {
                _req.peer_addr()
                    .map(|addr| addr.ip())
                    .unwrap_or_else(|| "unknown".parse::<IpAddr>().unwrap())
            });

        let mut _rs = HashMap::new();
        _rs.insert("ip", _ip);
        Ok(HttpResponse::Ok().json(_rs))
    }

    #[get("/ip/info/{ip}")]
    async fn ip_info(_ip: web::Path<String>) -> impl Responder {
        HttpResponse::Ok().json(&format!("Hello {_ip}!"))
    }

    #[get("/ip6/info/{ip}")]
    async fn ip6_info(_ip: web::Path<String>) -> impl Responder {
        HttpResponse::Ok().json(&format!("Hello {_ip}!"))
    }

    #[routes]
    #[get("/")]
    #[get("/version")]
    async fn _version() -> impl Responder {
        HttpResponse::Ok().json(&format!("{_VERSION_}"))
    }
}
