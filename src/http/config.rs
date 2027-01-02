use std::collections::HashSet;

/// Supported HTTP methods in FatBoy.
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
    Query,
    Any,
}

const DEFAULT_ALLOWED_HEADERS: &[&str] = &[
    "host",
    "connection",
    "content-length",
    "content-type",
    "accept",
    "accept-encoding",
    "user-agent",
    "cache-control",
    "authorization",
];
/// Converts an HTTP method string into a supported `HttpMethod`.
///
/// Returns `Err(())` if the method is not supported by FatBoy.
impl TryFrom<&str> for HttpMethod {
    type Error = ();

    fn try_from(method: &str) -> Result<Self, Self::Error> {
        match method {
            "GET" => Ok(Self::Get),
            "POST" => Ok(Self::Post),
            "PUT" => Ok(Self::Put),
            "PATCH" => Ok(Self::Patch),
            "DELETE" => Ok(Self::Delete),
            "HEAD" => Ok(Self::Head),
            "OPTIONS" => Ok(Self::Options),
            "QUERY" => Ok(Self::Query),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HttpConfig {
    allowed_methods: HashSet<HttpMethod>,
    allowed_headers: HashSet<String>,
}

impl HttpConfig {
    pub fn new() -> Self {
        Self {
            allowed_methods: HashSet::new(),
            allowed_headers: DEFAULT_ALLOWED_HEADERS
                .iter()
                .map(|header| header.to_string())
                .collect(),
        }
    }

    pub fn allow_methods<I>(&mut self, methods: I)
    where
        I: IntoIterator<Item = HttpMethod>,
    {
        self.allowed_methods.extend(methods);
    }

    pub fn is_method_allowed(&self, method: &HttpMethod) -> bool {
        self.allowed_methods.contains(&HttpMethod::Any)
            || self.allowed_methods.contains(method)
    }

    pub fn allow_headers<I, S>(&mut self, headers: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for header in headers {
            self.allowed_headers
                .insert(header.as_ref().to_lowercase());
        }
    }

    pub fn is_header_allowed(&self, header: &str) -> bool {
        self.allowed_headers.contains("*")
            || self.allowed_headers.contains(&header.to_lowercase())
    }
}

#[derive(Debug, Clone)]
pub struct CorsConfig {
    allowed_origins: HashSet<String>,
    allowed_methods: HashSet<HttpMethod>,
    allowed_headers: HashSet<String>,
    allow_credentials: bool,
}

impl CorsConfig {
    pub fn new() -> Self {
        Self {
            allowed_origins: HashSet::new(),
            allowed_methods: HashSet::new(),
            allowed_headers: HashSet::new(),
            allow_credentials: false,
        }
    }

    pub fn allow_origins<I, S>(&mut self, origins: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for origin in origins {
            self.allowed_origins
                .insert(origin.as_ref().to_string());
        }
    }
    
    pub fn is_origin_allowed(&self, origin: &str) -> bool {
        self.allowed_origins.contains("*")
            || self.allowed_origins.contains(origin)
    }

    pub fn allow_methods<I>(&mut self, methods: I)
    where
        I: IntoIterator<Item = HttpMethod>,
    {
        self.allowed_methods.extend(methods);
    }

    pub fn is_method_allowed(&self, method: &HttpMethod) -> bool {
        self.allowed_methods.contains(&HttpMethod::Any)
            || self.allowed_methods.contains(method)
    }

    pub fn allow_headers<I, S>(&mut self, headers: I)
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for header in headers {
            self.allowed_headers
                .insert(header.as_ref().to_lowercase());
        }
    }

    pub fn is_header_allowed(&self, header: &str) -> bool {
        self.allowed_headers.contains("*")
            || self.allowed_headers.contains(&header.to_lowercase())
    }

    pub fn allow_credentials(&mut self, allowed: bool) {
        self.allow_credentials = allowed;
    }

    pub fn credentials_allowed(&self) -> bool {
        self.allow_credentials
    }
}