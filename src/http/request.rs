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

    pub fn new<R: BufRead>(mut reader: R) -> Result<Self> {

        let (method, target, version) = Self::read_request_line(&mut reader)?;
        
        let headers: HashMap<String, String> = Self::read_headers(&mut reader)?;

        let body: Vec<u8> = Self::read_body(&mut reader, &headers)?;


        println!("{:#?}", method);
        println!("{:#?}", target);
        println!("{:#?}", version);
        println!("{:#?}", headers);
        println!("{:#?}", String::from_utf8_lossy(&body));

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
    fn read_request_line<R: BufRead>(reader: &mut R) -> Result<(String, String, String)>{
        let mut request_line = String::new();

        if reader.read_line(&mut request_line)? == 0 {
            return Err(Error::from(ErrorKind::UnexpectedEof));
        }

        let mut parts = request_line.split_whitespace();

        let method = parts.next().ok_or(Error::from(ErrorKind::InvalidData))?.to_string();
        let target = parts.next().ok_or(Error::from(ErrorKind::InvalidData))?.to_string();
        let version = parts.next().ok_or(Error::from(ErrorKind::InvalidData))?.to_string();

        if version != "HTTP/1.0" && version != "HTTP/1.1" {
            return Err(Error::from(ErrorKind::InvalidData));
        }
        
        if parts.next().is_some() {
            return Err(Error::from(ErrorKind::InvalidData));
        }


        Ok( (method,target,version) )
    }

    fn read_headers<R: BufRead>(reader: &mut R) -> Result<HashMap<String, String>> {
        let mut headers = HashMap::new();
        let mut line = String::new();
        
        loop {
            line.clear();

            if reader.read_line(&mut line)? == 0 {
                return Err(Error::from(ErrorKind::UnexpectedEof));
            }

            if line == "\r\n" || line == "\n" {
                break;
            }

            let (key, value) = line
            .trim_end_matches(['\r', '\n'])
            .split_once(':')
            .ok_or(Error::from(ErrorKind::InvalidData))?;

            let key = key.trim().to_lowercase();
            if !Self::is_valid_header_name(&key) {
                return Err(Error::from(ErrorKind::InvalidData));
            }
            if headers.insert(key, value.trim().to_string()).is_some() {
                return Err(Error::from(ErrorKind::InvalidData));
            }
        }

        Ok(headers)

    }

    fn read_body<R: BufRead>(reader: &mut R,headers: &HashMap<String, String>) -> Result<Vec<u8>> {
        let content_length = headers
        .get("content-length")
        .map(|value| value.parse::<usize>())
        .transpose()
        .map_err(|_| Error::from(ErrorKind::InvalidData))?
        .unwrap_or(0);

        const MAX_BODY_SIZE: usize = 10 * 1024 * 1024; // 10 MB

        if content_length > MAX_BODY_SIZE {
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

