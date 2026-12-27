use std::{
    io::{BufRead, Error, ErrorKind, Result},
    collections::HashMap,
};
use crate::http::config::HttpMethod;
    

#[derive(Debug)]
pub struct Request {
    pub(crate) method: String,
    pub(crate) target: String,
    pub(crate) version: String,
    pub(crate) headers: HashMap<String, String>,
}
impl Request {

    pub fn new<R: BufRead>(reader: R) -> Result<Self> {
        let http_request: Vec<String> = reader
        .lines()
        .take_while(|line| match line {
            Ok(line) => !line.is_empty(),
            Err(_) => true,
        })
        .collect::<Result<Vec<_>>>()?;


        let request_line = http_request
        .first()
        .ok_or(Error::from(ErrorKind::UnexpectedEof))?;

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

        let headers: HashMap<String, String> = http_request
        .into_iter()
        .skip(1)
        .map(|header| {
            let (key, value) = header
                .split_once(':')
                .ok_or(Error::from(ErrorKind::InvalidData))?;

            let key = key.trim().to_lowercase();

            if key.is_empty() {
                return Err(Error::from(ErrorKind::InvalidData));
            }

            Ok((key, value.trim().to_string()))
        })
        .collect::<Result<HashMap<_, _>>>()?;

        Ok(Self {
            method,
            target,
            version,
            headers
        })


    }

    pub fn http_method(&self) -> std::result::Result<HttpMethod, ()> {
        HttpMethod::try_from(self.method.as_str())
    }
}
