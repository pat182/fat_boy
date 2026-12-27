use std::{
    // fs,
    io::{
        BufReader, 
        // Write
    },
    net::TcpStream,
    // thread,
    // time::Duration,
};
use crate::http;

pub fn handle_connection(mut stream: TcpStream) -> std::io::Result<()> {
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

    println!("Method: {:?}", method);
    println!("Target: {}", request.target);
    println!("Version: {}", request.version);
    println!("Headers: {:#?}", request.headers);

    Ok(())
}