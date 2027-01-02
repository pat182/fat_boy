 use crate::http;
 #[test]
 fn test_parse_valid_get_request() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host: localhost:7878\r\n",
        "User-Agent: FatBoy\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request);

    let request = http::Request::new(&mut reader).unwrap();
    
    assert_eq!(request.method, "GET");
    assert_eq!(request.target, "/");
    assert_eq!(request.version, "HTTP/1.1");
    assert_eq!(request.headers.len(), 2);
}

#[test]
fn test_missing_request_line() {
    let raw_request = "";
    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}

#[test]
fn test_malformed_request_line() {
    let raw_request = "GET /\r\n\r\n";
    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}

#[test]
fn test_request_without_headers() {
    let raw_request = "GET / HTTP/1.1\r\n\r\n";
    let mut reader = std::io::Cursor::new(raw_request);

    let result =  http::Request::new(&mut reader).unwrap();

    assert!(result.headers.is_empty());
}

#[test]
fn test_malformed_header() {

    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host: localhost\r\n",
        "InvalidHeader\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}
#[test]
fn test_extra_request_line_component() {
    let raw_request = "GET / HTTP/1.1 EXTRA\r\n\r\n";
    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}

#[test]
fn test_empty_header_name() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        ": localhost\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request);
    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}

#[test]
fn test_header_value_with_colon() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Location: http://localhost:7878/home\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request);
    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(
        request.headers.get("location").unwrap(),
        "http://localhost:7878/home"
        );
}

#[test]
fn test_empty_header_value() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "X-Custom-Header:\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request);
    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(
        request.headers.get("x-custom-header").unwrap(),
        ""
        );
}

#[test]
fn test_header_name_case_insensitive() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "HOST: localhost\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request);
    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(
        request.headers.get("host").unwrap(),
        "localhost"
        );
}
#[test]
fn test_unsupported_http_version() {
    let raw_request = "GET / HTTP/2.0\r\n\r\n";

    let mut reader = std::io::Cursor::new(raw_request);
    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}
#[test]
fn test_parse_valid_http_1_0_request() {
    let raw_request = "GET / HTTP/1.0\r\n\r\n";

    let mut reader = std::io::Cursor::new(raw_request);
    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(request.version, "HTTP/1.0");
}
#[test]
fn test_parse_valid_query_request() {
    let raw_request = concat!(
        "QUERY /database HTTP/1.1\r\n",
        "Host: localhost:7878\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request.as_bytes());

    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(request.method, "QUERY");
    assert_eq!(request.target, "/database");
    assert_eq!(request.version, "HTTP/1.1");
    assert_eq!(request.headers.len(), 1);
}
#[test]
fn test_request_http_method_conversion() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host: localhost:7878\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request.as_bytes());
    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(request.http_method(), Ok(http::config::HttpMethod::Get));
}
#[test]
fn test_request_http_method_conversion_unsupported() {
    let raw_request = concat!(
        "CUSTOM / HTTP/1.1\r\n",
        "Host: localhost:7878\r\n",
        "\r\n"
        );

    let mut reader = std::io::Cursor::new(raw_request.as_bytes());
    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(request.http_method(), Err(()));
}

#[test]
fn test_header_name_with_invalid_character() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Bad@Header: value\r\n",
        "\r\n"
    );

    let mut reader = std::io::Cursor::new(raw_request);

    assert!(http::Request::new(&mut reader).is_err());
}

#[test]
fn test_header_name_with_spaces() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Invalid Header: value\r\n",
        "\r\n"
    );

    let mut reader = std::io::Cursor::new(raw_request);

    assert!(http::Request::new(&mut reader).is_err());

}
#[test]
fn test_duplicate_header_same_value() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host: localhost\r\n",
        "Host: localhost\r\n",
        "\r\n"
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}

#[test]
fn test_duplicate_header_different_values() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Accept: application/json\r\n",
        "Accept: text/plain\r\n",
        "\r\n"
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}

#[test]
fn test_duplicate_header_different_case() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host: localhost\r\n",
        "HOST: example.com\r\n",
        "\r\n"
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}
// body

#[test]
fn test_parse_valid_post_body() {
    let raw_request = concat!(
        "POST /users HTTP/1.1\r\n",
        "Host: localhost:7878\r\n",
        "Content-Length: 11\r\n",
        "\r\n",
        "Hello World"
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(request.body(), b"Hello World");
}

#[test]
fn test_body_exceeds_max_size() {
    let raw_request = format!(
        "POST /upload HTTP/1.1\r\n\
         Content-Length: {}\r\n\
         \r\n",
        10 * 1024 * 1024 + 1
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}

#[test]
fn test_incomplete_request_body() {
    let raw_request = concat!(
        "POST /users HTTP/1.1\r\n",
        "Host: localhost:7878\r\n",
        "Content-Length: 10\r\n",
        "\r\n",
        "Hello"
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}
