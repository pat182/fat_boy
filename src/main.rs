// mod handlers;
// mod routes;

use fat_boy::{
    http::config::HttpMethod,
    server::FatBoyServer,
    router::Router
};

fn main() {

    let mut router = Router::new();

    // routes::home::register(&mut router);


    let methods = [
        HttpMethod::Any
    ];

    let headers = [
        "Authorization",
        "Content-Type",
        "Accept",
        "Postman-Token"

    ];

    let server = match FatBoyServer::new() {
        Ok(server) => server,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };

    let server = server
    // HTTP configuration
    .allow_methods(methods)
    .allow_headers(headers)

    // CORS configuration
    .allow_origins(["*"])
    .cors_methods([HttpMethod::Any])
    .cors_headers(["*"])
    .allow_credentials(true)
    .router(router);

    if let Err(error) = server.run() {
        eprintln!("Server error: {error}");
    }
}