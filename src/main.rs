use fat_boy::{
    http::config::HttpMethod,
    server::FatBoyServer,
};

fn main() {
    let methods = [HttpMethod::Any];

    let headers = [
        "Authorization",
        "Content-Type",
        "Accept",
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
    .allow_credentials(true);

    if let Err(error) = server.run() {
        eprintln!("Server error: {error}");
    }
}