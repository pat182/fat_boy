use crate::http;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_response_to_bytes() {
        let mut response = http::Response::new(200, "OK");

        response
            .headers_mut()
            .insert("Content-Type", "text/plain");

        response.set_body("Hello from FatBoy!");

        let result = String::from_utf8(response.to_bytes()).unwrap();

        assert!(result.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(result.contains("content-type: text/plain\r\n"));
        assert!(result.ends_with("\r\n\r\nHello from FatBoy!"));
    }
}