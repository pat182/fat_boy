use crate::http::header::Headers;

pub struct Response {
    status_code: u16,
    reason_phrase: String,
    headers: Headers,
    body: String,
}

impl Response {
    pub fn new(status_code: u16, reason_phrase: impl Into<String>) -> Self {
        Self {
            status_code,
            reason_phrase: reason_phrase.into(),
            headers: Headers::default(),
            body: String::new(),
        }
    }
    pub fn set_body(&mut self, body: impl Into<String>) {
        self.body = body.into();
    }
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    pub fn headers_mut(&mut self) -> &mut Headers {
        &mut self.headers
    }
    pub fn status_code(&self) -> u16 {
        self.status_code
    }

    pub fn reason_phrase(&self) -> &str {
        &self.reason_phrase
    }
    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn set_content_type(&mut self, content_type: impl Into<String>) {
        self.headers.insert("Content-Type", content_type);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut response = format!(
            "HTTP/1.1 {} {}\r\n",
            self.status_code,
            self.reason_phrase
        );

        for (name, value) in self.headers.iter() {
            response.push_str(&format!("{name}: {value}\r\n"));
        }

        response.push_str("\r\n");
        response.push_str(&self.body);

        response.into_bytes()
    }

}