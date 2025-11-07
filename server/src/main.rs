#![allow(unused)]

use std::sync::Mutex;
use std::time::Instant;

// External crate imports
use actix_files::{Files, NamedFile};
use actix_web::{
    dev::{fn_service, ServiceRequest, ServiceResponse},
    get,
    middleware::Logger,
    post,
    web::{self, Data},
    App, HttpResponse, HttpServer, Responder,
};
use env_logger::Env;

use actix_web::HttpRequest;

pub struct AppState {}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    use actix_files::{Files, NamedFile};
    use actix_web::web::Data;
    use actix_web::{
        dev::{fn_service, ServiceRequest, ServiceResponse},
        http::header,
        middleware::{DefaultHeaders, Logger},
        web, App, HttpServer,
    };
    use env_logger::Env;
    use std::sync::Mutex;

    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let app_state = Data::new(Mutex::new(AppState {}));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);
    let dev = true; // set via env/config as you like

    let cache_assets = if dev {
        "no-store"
    } else {
        "public, max-age=31536000, immutable"
    };
    let cache_html = if dev { "no-cache" } else { "no-cache" };

    println!("Starting server on port {}", port);

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .wrap(Logger::new("%a \"%r\" %s %b \"%{User-Agent}i\" %T"))
            // Serve /assets (WASM, images, etc.)
            .service(
                web::scope("/assets")
                    .wrap(DefaultHeaders::new().add((header::CACHE_CONTROL, cache_assets)))
                    .service(
                        Files::new("", "./wasm/assets")
                            .use_last_modified(true)
                            .use_etag(true)
                            .prefer_utf8(true),
                    ),
            )
            // FIX: Serve /target (your bevy_game.js is requested here)
            .service(
                web::scope("/target")
                    .wrap(DefaultHeaders::new().add((header::CACHE_CONTROL, cache_assets)))
                    .service(
                        Files::new("", "./wasm/target") // <-- if your file is at ./wasm/target/bevy_game.js
                            .use_last_modified(true)
                            .use_etag(true)
                            .prefer_utf8(true),
                    ),
            )
            // Root + index.html (fallback) — keep last
            .service(
                web::scope("/")
                    .wrap(DefaultHeaders::new().add((header::CACHE_CONTROL, cache_html)))
                    .service(
                        Files::new("", "./wasm")
                            .index_file("index.html")
                            .use_last_modified(true)
                            .use_etag(true)
                            .prefer_utf8(true)
                            .default_handler(fn_service(|req: ServiceRequest| async {
                                let (req, _) = req.into_parts();
                                let file = NamedFile::open_async("./wasm/index.html").await?;
                                let res = file.into_response(&req);
                                Ok(ServiceResponse::new(req, res))
                            })),
                    ),
            )
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
