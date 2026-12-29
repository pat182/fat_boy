use std::{
    io::{Result,BufReader, Write},
    net::TcpStream,
};

use crate::{
    router::Router,
    http::{self,config::{CorsConfig, HttpConfig}},
    // Response,
};

pub fn handle_connection(
    mut stream: TcpStream,
    http_config: &HttpConfig,
    cors_config: &CorsConfig,
    router: &Router
) -> Result<()> {
    let mut buf_reader = BufReader::new(&mut stream);

    let request = http::Request::new(&mut buf_reader)?;


    let method = request
        .http_method()
        .map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Unsupported HTTP method",
            )
        })?;
    // println!("Method: {:?}", method);
    // println!("Target: {}", request.target);
    // println!("Version: {}", request.version);
    // println!("Headers: {:#?}", request.headers);
    if !http_config.is_method_allowed(&method) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "HTTP method not allowed",
        ));
    }

    for header in request.headers.keys() {
        if !http_config.is_header_allowed(header) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("HTTP header not allowed: {header}"),
            ));
        }
    }

    // CORS origin validation
    let allowed_origin = request
        .headers
        .get("origin")
        .filter(|origin| cors_config.is_origin_allowed(origin))
        .map(|origin| origin.as_str());

    let allow_credentials = allowed_origin
        .filter(|_| cors_config.credentials_allowed())
        .map(|_| "true");

    let vary_origin = allowed_origin.is_some();


    // HTTP response
    let mut response = router.handle(&request);

    response
        .headers_mut()
        .insert("Connection", "close");

    if let Some(origin) = allowed_origin {
        response
            .headers_mut()
            .insert("Access-Control-Allow-Origin", origin);
    }

    if let Some(credentials) = allow_credentials {
        response
            .headers_mut()
            .insert("Access-Control-Allow-Credentials", credentials);
    }

    if vary_origin {
        response
            .headers_mut()
            .insert("Vary", "Origin");
    }

    stream.write_all(&response.to_bytes())?;
    stream.flush()?;

    Ok(())
}