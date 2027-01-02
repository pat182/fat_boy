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
    let raw_request = "GET / HTTP/1.0\r\n\r\n";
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
        "GET / HTTP/1.0\r\n",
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
        "GET / HTTP/1.0\r\n",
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
fn test_http_1_1_requires_host_header() {
    let raw_request = "GET / HTTP/1.1\r\n\r\n";

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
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
#[test]
fn test_negative_content_length() {
    let raw_request = concat!(
        "POST / HTTP/1.1\r\n",
        "Content-Length: -10\r\n",
        "\r\n"
    );

    let mut reader = std::io::Cursor::new(raw_request);
    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}
#[test]
fn test_header_value_exceeds_max_size() {
    let x = "a".repeat(8193);

    let raw_request = format!(
        "GET / HTTP/1.1\r\n\
         Custom-Header: {}\r\n\
         \r\n",
        x
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}
#[test]
fn test_header_value_passed_max_size() {
    let x = "a".repeat(8192);

    let raw_request = format!(
        "GET / HTTP/1.0\r\n\
         Custom-Header: {}\r\n\
         \r\n",
        x
    );

    let mut reader = std::io::Cursor::new(raw_request);

    let result = http::Request::new(&mut reader);

    assert!(result.is_ok());
}
#[test]
fn test_header_size_at_max_limit() {
    let a = "a".repeat(8187);
    let b = "b".repeat(8187);
    let c = "c".repeat(8186);
    let d = "d".repeat(8186);

    let raw_request = format!(
        "GET / HTTP/1.0\r\n\
         A: {}\r\n\
         B: {}\r\n\
         C: {}\r\n\
         D: {}\r\n\
         \r\n",
        a, b, c, d
    );

    let mut reader = std::io::Cursor::new(raw_request);
    let result = http::Request::new(&mut reader);

    assert!(result.is_ok());
}
#[test]
fn test_header_line_exceeds_remaining_budget() {
    let padding = "a".repeat(32 * 1024);

    let raw_request = format!(
        "GET / HTTP/1.1\r\nX: {}\r\n\r\n",
        padding
    );

    let mut reader = std::io::Cursor::new(raw_request);
    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}
#[test]
fn rejects_too_many_headers() {
    let mut request = String::from("GET / HTTP/1.1\r\n");

    for i in 0..=102 {
        request.push_str(&format!("X-Test-{}: value\r\n", i));
    }

    request.push_str("\r\n");

    let result = http::Request::new(request.as_bytes());

    assert!(result.is_err());
}

#[test]
fn test_crlf_split_between_buffers() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host: localhost\r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    // Force the reader to expose only one byte at a time.
    let mut reader = std::io::BufReader::with_capacity(1, cursor);

    let request = http::Request::new(&mut reader).unwrap();

    assert_eq!(request.headers.len(), 1);
    assert_eq!(request.header("host"), Some("localhost"));
}
#[test]
fn test_request_line_lf_only() {
    let raw_request = concat!(
        "GET / HTTP/1.1\n",
        "Host: localhost\r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_err());
}

#[test]
fn test_header_value_with_null_byte() {
    assert!(!http::request_validation::is_valid_header_value("hello\0world"));
}

#[test]
fn test_header_value_with_carriage_return() {
    assert!(!http::request_validation::is_valid_header_value("hello\rworld"));
}

#[test]
fn test_header_value_with_line_feed() {
    assert!(!http::request_validation::is_valid_header_value("hello\nworld"));
}

#[test]
fn test_header_value_with_bell_character() {
    assert!(!http::request_validation::is_valid_header_value("hello\x07world"));
}

#[test]
fn test_header_value_with_delete_character() {
    assert!(!http::request_validation::is_valid_header_value("hello\x7Fworld"));
}

#[test]
fn test_request_line_at_max_size() {
    let target_size = (8 * 1024) - 15;
    let target = format!("/{}", "a".repeat(target_size - 1));

    let raw_request = format!(
        "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n",
        target
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_ok());
}

#[test]
fn test_request_line_exceeds_max_size() {
    let target_size = (8 * 1024) - 14;
    let target = format!("/{}", "a".repeat(target_size - 1));

    let raw_request = format!(
        "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n",
        target
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_err());
}
#[test]
fn test_request_line_single_spaces() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host: localhost\r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_ok());
}
#[test]
fn test_request_line_multiple_spaces() {
    let raw_request = concat!(
        "GET    /    HTTP/1.1\r\n",
        "Host: localhost\r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_err());
}

#[test]
fn test_request_line_tab_separators() {
    let raw_request = concat!(
        "GET\t/\tHTTP/1.1\r\n",
        "Host: localhost\r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_err());
}

#[test]
fn test_invalid_http_method_token() {
    let raw_request = concat!(
        "GE@T / HTTP/1.1\r\n",
        "Host: localhost\r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_err());
}

#[test]
fn test_empty_host_value() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host:\r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_err());
}

#[test]
fn test_whitespace_only_host_value() {
    let raw_request = concat!(
        "GET / HTTP/1.1\r\n",
        "Host:     \r\n",
        "\r\n"
    );

    let cursor = std::io::Cursor::new(raw_request.as_bytes());

    let result = http::Request::new(cursor);

    assert!(result.is_err());
}

//===========Request BODY TESTS================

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
#[test]
fn test_content_length_with_transfer_encoding() {
    let raw_request = concat!(
        "POST / HTTP/1.1\r\n",
        "Content-Length: 10\r\n",
        "Transfer-Encoding: chunked\r\n",
        "\r\n",
        "0123456789"
    );
    
    let mut reader = std::io::Cursor::new(raw_request);
    let result = http::Request::new(&mut reader);

    assert!(result.is_err());
}


//===========Request Host Header validation TESTS================
#[test]
fn test_valid_host_values() {
    let hosts = [
        "example.com",
        "localhost",
        "sub.example.com",
        "example.com.",
        "example.com:8080",
        "127.0.0.1",
        "127.0.0.1:3000",
        "[::1]",
        "[::1]:8080",
        "[2001:db8::1]",
        "[2001:db8::1]:443",
    ];

    for host in hosts {
        let raw_request = format!(
            "GET / HTTP/1.1\r\nHost: {}\r\n\r\n",
            host
        );

        let cursor = std::io::Cursor::new(raw_request.as_bytes());
        let result = http::Request::new(cursor);

        assert!(result.is_ok(), "Expected valid Host: {}", host);
    }
}

#[test]
fn test_invalid_host_values() {
    let hosts = [
        "",
        " ",
        "example..com",
        ".example.com",
        "-example.com",
        "example-.com",
        "example.com..",
        "example.com:abc",
        "example.com:",
        "example.com:65536",
        "999.999.999.999",
        "256.256.256.256",
        "::1",
        "[::1",
        "::1]",
        "[invalid]",
        "[::1]:",
        "[::1]:abc",
        "[::1]:65536",
        "[::1]extra",
        "example.com:80:90",
    ];

    for host in hosts {
        let raw_request = format!(
            "GET / HTTP/1.1\r\nHost: {}\r\n\r\n",
            host
        );

        let cursor = std::io::Cursor::new(raw_request.as_bytes());
        let result = http::Request::new(cursor);

        assert!(result.is_err(), "Expected invalid Host: {:?}", host);
    }
}

#[test]
fn test_host_port_boundaries() {
    let valid_hosts = [
        "example.com:0",
        "example.com:1",
        "example.com:65535",
    ];

    let invalid_hosts = [
        "example.com:-1",
        "example.com:65536",
        "example.com:999999",
    ];

    for host in valid_hosts {
        let raw_request = format!(
            "GET / HTTP/1.1\r\nHost: {}\r\n\r\n",
            host
        );

        let cursor = std::io::Cursor::new(raw_request.as_bytes());
        assert!(
            http::Request::new(cursor).is_ok(),
            "Expected valid Host: {}",
            host
        );
    }

    for host in invalid_hosts {
        let raw_request = format!(
            "GET / HTTP/1.1\r\nHost: {}\r\n\r\n",
            host
        );

        let cursor = std::io::Cursor::new(raw_request.as_bytes());
        assert!(
            http::Request::new(cursor).is_err(),
            "Expected invalid Host: {}",
            host
        );
    }
}
