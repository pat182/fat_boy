use std::{
    fs,
    io::{BufRead, BufReader, Error, ErrorKind, Write},
    net::TcpStream,
    thread,
    time::Duration,
};

pub fn handle_connection(mut stream: TcpStream) -> std::io::Result<()> {
    let buf_reader = BufReader::new(&mut stream);

    let request_line = buf_reader
    .lines()
    .next()
    .ok_or(Error::from(ErrorKind::UnexpectedEof))??;

    let (status_line, content_type, contents) = match &request_line[..] {
        "GET / HTTP/1.1" => {
            (
                "HTTP/1.1 200 OK",
                "text/html",
                fs::read_to_string("hello.html")?,
                )
        }
        "GET /sleep HTTP/1.1" => {
            println!("");
            thread::sleep(Duration::from_secs(5));
            (
                "HTTP/1.1 200 OK",
                "application/json",
                String::from(r#"{"message":"Hello from FatBoy!","status":"success"}"#),
            )
        }
        "GET /api/hello HTTP/1.1" => {
            (
                "HTTP/1.1 200 OK",
                "application/json",
                String::from(r#"{"message":"Hello from FatBoy!","status":"success"}"#),
                )
        }
        _ => {
            (
                "HTTP/1.1 404 NOT FOUND",
                "text/html",
                fs::read_to_string("404.html")?,
                )
        }
    };

    let length = contents.len();

    let response = format!(
        "{status_line}\r\nContent-Type: {content_type}\r\nContent-Length: {length}\r\n\r\n{contents}"
        );

    stream.write_all(response.as_bytes())?;

    Ok(())
}