use crate::http;

#[test]
fn test_allow_http_method() {
    let mut config = http::config::HttpConfig::new();
    config.allow_methods([http::config::HttpMethod::Get]);

    assert!(config.is_method_allowed(&http::config::HttpMethod::Get));
}

#[test]
fn test_reject_disallowed_http_method() {
    let mut config = http::config::HttpConfig::new();
    config.allow_methods([http::config::HttpMethod::Get]);

    assert!(!config.is_method_allowed(&http::config::HttpMethod::Post));
}

#[test]
fn test_allow_multiple_http_methods() {
    let mut config = http::config::HttpConfig::new();
    config.allow_methods([
        http::config::HttpMethod::Get,
        http::config::HttpMethod::Post,
        http::config::HttpMethod::Delete,
    ]);

    assert!(config.is_method_allowed(&http::config::HttpMethod::Get));
    assert!(config.is_method_allowed(&http::config::HttpMethod::Post));
    assert!(config.is_method_allowed(&http::config::HttpMethod::Delete));
    assert!(!config.is_method_allowed(&http::config::HttpMethod::Put));
}

#[test]
fn test_allow_http_header() {
    let mut config = http::config::HttpConfig::new();
    config.allow_headers(["Content-Type"]);

    assert!(config.is_header_allowed("Content-Type"));
}

#[test]
fn test_header_names_are_case_insensitive() {
    let mut config = http::config::HttpConfig::new();
    config.allow_headers(["Content-Type"]);

    assert!(config.is_header_allowed("content-type"));
    assert!(config.is_header_allowed("CONTENT-TYPE"));
}

#[test]
fn test_reject_disallowed_http_header() {
    let config = http::config::HttpConfig::new();

    assert!(!config.is_header_allowed("X-UNKNOWN-HEADER"));
}

#[test]
fn test_allow_cors_origin() {
    let mut config = http::config::CorsConfig::new();
    config.allow_origins(["http://localhost:5173"]);

    assert!(config.is_origin_allowed("http://localhost:5173"));
}

#[test]
fn test_reject_disallowed_cors_origin() {
    let mut config = http::config::CorsConfig::new();
    config.allow_origins(["http://localhost:5173"]);

    assert!(!config.is_origin_allowed("http://localhost:5174"));
}

#[test]
fn test_allow_cors_credentials() {
    let mut config = http::config::CorsConfig::new();
    config.allow_credentials(true);

    assert!(config.credentials_allowed());
}

#[test]
fn test_cors_credentials_disabled_by_default() {
    let config = http::config::CorsConfig::new();

    assert!(!config.credentials_allowed());
}

#[test]
fn test_allow_all_cors_methods() {
    let mut config = http::config::CorsConfig::new();
    config.allow_methods([http::config::HttpMethod::Any]);

    assert!(config.is_method_allowed(&http::config::HttpMethod::Get));
    assert!(config.is_method_allowed(&http::config::HttpMethod::Post));
    assert!(config.is_method_allowed(&http::config::HttpMethod::Delete));
}

#[test]
fn test_allow_all_cors_headers() {
    let mut config = http::config::CorsConfig::new();
    config.allow_headers(["*"]);

    assert!(config.is_header_allowed("Authorization"));
    assert!(config.is_header_allowed("Content-Type"));
    assert!(config.is_header_allowed("X-DEVICE-TOKEN"));
}

#[test]
fn test_allow_query_method() {
    let mut config = http::config::HttpConfig::new();
    config.allow_methods([http::config::HttpMethod::Query]);

    assert!(config.is_method_allowed(&http::config::HttpMethod::Query));
}

#[test]
fn test_convert_supported_http_methods() {
    let methods = [
        ("GET", http::config::HttpMethod::Get),
        ("POST", http::config::HttpMethod::Post),
        ("PUT", http::config::HttpMethod::Put),
        ("PATCH", http::config::HttpMethod::Patch),
        ("DELETE", http::config::HttpMethod::Delete),
        ("HEAD", http::config::HttpMethod::Head),
        ("OPTIONS", http::config::HttpMethod::Options),
        ("QUERY", http::config::HttpMethod::Query),
    ];

    for (method, expected) in methods {
        assert_eq!(http::config::HttpMethod::try_from(method), Ok(expected));
    }
}

#[test]
fn test_reject_unsupported_http_method() {
    let result = http::config::HttpMethod::try_from("CUSTOM");

    assert_eq!(result, Err(()));
}

#[test]
fn test_reject_any_as_http_method() {
    let result = http::config::HttpMethod::try_from("ANY");

    assert_eq!(result, Err(()));
}