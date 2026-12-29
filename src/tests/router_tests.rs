use std::io::Cursor;
use crate::http::{Request,Response};
use crate::router::Router;

fn create_request(raw: &str) -> Request {
    Request::new(Cursor::new(raw)).unwrap()
}

fn get_handler(_request: &Request) -> Response {
    let mut response = Response::new(200, "OK");
    response.set_body("GET handler");
    response
}

fn post_handler(_request: &Request) -> Response {
    let mut response = Response::new(201, "Created");
    response.set_body("POST handler");
    response
}

#[test]
fn test_get_route() {
    let mut router = Router::new();
    router.get("/", get_handler);

    let request = create_request(
        "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n"
        );

    let response = router.handle(&request);

    assert!(
        response.to_bytes().windows(11).any(|w| w == b"GET handler")
        );
}

#[test]
fn test_post_route() {
    let mut router = Router::new();
    router.post("/users", post_handler);

    let request = create_request(
        "POST /users HTTP/1.1\r\nHost: localhost\r\n\r\n"
        );

    let response = router.handle(&request);

    assert!(
        response.to_bytes().windows(12).any(|w| w == b"POST handler")
        );
}

#[test]
fn test_unknown_route_returns_404() {
    let router = Router::new();

    let request = create_request(
        "GET /unknown HTTP/1.1\r\nHost: localhost\r\n\r\n"
        );

    let response = router.handle(&request);
    let bytes = response.to_bytes();

    assert!(bytes.windows(13).any(|w| w == b"404 Not Found"));
}

#[test]
fn test_wrong_method_returns_404() {
    let mut router = Router::new();
    router.get("/", get_handler);

    let request = create_request(
        "POST / HTTP/1.1\r\nHost: localhost\r\n\r\n"
        );

    let response = router.handle(&request);

    assert!(
        response.to_bytes().windows(15).any(|w| w == b"Route not found")
        );
}
