use std::{
    io::{BufRead, 
        // Read, 
    Error, ErrorKind, Result},
    collections::HashMap,
};
use crate::http::config::HttpMethod;
    

#[derive(Debug)]
pub struct Request {
    pub(crate) method: String,
    pub(crate) target: String,
    pub(crate) version: String,
    pub(crate) headers: HashMap<String, String>,
    pub(crate) body: Vec<u8>,
}
impl Request {
    const MAX_HEADER_VALUE_SIZE: usize = 8 * 1024; // 8 KB
    const MAX_REQUEST_LINE_SIZE: usize = 8 * 1024; // 8 KB
    const MAX_BODY_SIZE: usize = 10 * 1024 * 1024; // 10 MB
    const MAX_HEADER_SIZE: usize = 32 * 1024; // 32 KB
    const MAX_HEADER_COUNT: usize = 100;

    pub fn new<R: BufRead>(mut reader: R) -> Result<Self> {

        let (method, target, version) = Self::read_request_line(&mut reader)?;
        
        let headers: HashMap<String, String> = Self::read_headers(&mut reader)?;

        let body: Vec<u8> = Self::read_body(&mut reader, &headers)?;

        Ok(Self {
            method,
            target,
            version,
            headers,
            body
        })


    }

    fn is_valid_header_name(name: &str) -> bool {
        !name.is_empty() &&
        name.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() ||
            b"!#$%&'*+-.^_`|~".contains(&byte)
        })
    }
    fn read_request_line<R: BufRead>(reader: &mut R) -> Result<(String, String, String)> {
        let mut request_line = Vec::new();

        loop {
            let available = reader.fill_buf()?;

            if available.is_empty() {
                return Err(Error::from(ErrorKind::UnexpectedEof));
            }

            let newline_pos = available.iter().position(|&byte| byte == b'\n');

            let length = match newline_pos {
                Some(pos) => pos + 1,
                None => available.len(),
            };

            if length > Self::MAX_REQUEST_LINE_SIZE.saturating_sub(request_line.len()) {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            request_line.extend_from_slice(&available[..length]);
            reader.consume(length);

            if newline_pos.is_some() {
                break;
            }
        }

        if !request_line.ends_with(b"\r\n") {
            return Err(Error::from(ErrorKind::InvalidData));
        }

        let request_line = String::from_utf8(request_line)
            .map_err(|_| Error::from(ErrorKind::InvalidData))?;
        
        let mut parts = request_line.split_whitespace();
        
        let method: String = parts.next().ok_or(Error::from(ErrorKind::InvalidData))?.to_string();
        let target: String = parts.next().ok_or(Error::from(ErrorKind::InvalidData))?.to_string();
        let version: String = parts.next().ok_or(Error::from(ErrorKind::InvalidData))?.to_string();

        if version != "HTTP/1.0" && version != "HTTP/1.1" {
            return Err(Error::from(ErrorKind::InvalidData));
        }
        
        if parts.next().is_some() {
            return Err(Error::from(ErrorKind::InvalidData));
        }


        Ok( (method,target,version) )
    }

    pub(crate) fn is_valid_header_value(value: &str) -> bool {
        value.chars().all(|ch| {
            ch == '\t' || !ch.is_control()
        })
    }
    fn read_header_line<R: BufRead>(
        reader: &mut R,
        line: &mut Vec<u8>,
        remaining: usize,
    ) -> Result<usize> {
        line.clear();

        loop {
            let available = reader.fill_buf()?;

            if available.is_empty() {
                return Err(Error::from(ErrorKind::UnexpectedEof));
            }

            if line.ends_with(b"\r") && available[0] != b'\n' {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            let mut length = available.len();
            let mut found_crlf = false;

            for i in 0..available.len() {
                match available[i] {
                    b'\n' => {
                        if i == 0 {
                            if !line.ends_with(b"\r") {
                                return Err(Error::from(ErrorKind::InvalidData));
                            }
                        } else if available[i - 1] != b'\r' {
                            return Err(Error::from(ErrorKind::InvalidData));
                        }

                        length = i + 1;
                        found_crlf = true;
                        break;
                    }

                    b'\r' if i + 1 < available.len() && available[i + 1] != b'\n' => {
                        return Err(Error::from(ErrorKind::InvalidData));
                    }

                    _ => {}
                }
            }

            if length > remaining.saturating_sub(line.len()) {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            line.extend_from_slice(&available[..length]);
            reader.consume(length);

            if found_crlf {
                return Ok(line.len());
            }
        }
    }

    fn read_headers<R: BufRead>(reader: &mut R) -> Result<HashMap<String, String>> {
        let mut headers = HashMap::new();
        let mut line = Vec::new();
        let mut total_header_size = 0;

        loop {
            let remaining = Self::MAX_HEADER_SIZE - total_header_size;

            let line_size = Self::read_header_line(reader, &mut line, remaining)?;

            total_header_size += line_size;

            if line == b"\r\n" {
                break;
            }

            let line = std::str::from_utf8(&line)
                .map_err(|_| Error::from(ErrorKind::InvalidData))?;

            let (key, value) = line
                .strip_suffix("\r\n")
                .ok_or(Error::from(ErrorKind::InvalidData))?
                .split_once(':')
                .ok_or(Error::from(ErrorKind::InvalidData))?;

            let key = key.to_lowercase();
            let value = value.trim();

            if !Self::is_valid_header_name(&key) {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            if !Self::is_valid_header_value(value) {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            if value.len() > Self::MAX_HEADER_VALUE_SIZE {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            if headers.insert(key, value.to_string()).is_some() {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            if headers.len() > Self::MAX_HEADER_COUNT {
                return Err(Error::from(ErrorKind::InvalidData));
            }

        }
        // print!("Headers: {headers:#?}\n");
        Ok(headers)
    }

    fn read_body<R: BufRead>(reader: &mut R,headers: &HashMap<String, String>) -> Result<Vec<u8>> {

        if headers.contains_key("transfer-encoding") {
            return Err(Error::from(ErrorKind::InvalidData));
        }

        let content_length = match headers.get("content-length") {
            Some(value) => {
                if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(Error::from(ErrorKind::InvalidData));
                }

                value.parse::<usize>()
                    .map_err(|_| Error::from(ErrorKind::InvalidData))?
            }
            None => 0,
        };

        if content_length > Self::MAX_BODY_SIZE {
            return Err(Error::from(ErrorKind::InvalidData));
        }

        let mut body = vec![0; content_length];
        reader.read_exact(&mut body)?;


        Ok(body)

    }

    pub fn http_method(&self) -> std::result::Result<HttpMethod, ()> {
        HttpMethod::try_from(self.method.as_str())
    }

    pub fn target(&self) -> &str {
        &self.target
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
    pub fn body(&self) -> &[u8] {
        &self.body
    }
}

