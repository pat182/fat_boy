use std::{
    env,
    error::Error,
    io::Error as IoError,
    net::TcpListener,
    sync::Arc
};

use crate::{
    http::config::{CorsConfig, HttpConfig, HttpMethod},
    router::Router,
    server::{banner,handle_connection},
    thread_pool::ThreadPool,
};

#[derive(Debug)]
pub struct FatBoyServer {
    listener: TcpListener,
    http_config: Arc<HttpConfig>,
    cors_config: Arc<CorsConfig>,
    router: Arc<Router>,
}

impl FatBoyServer {
    pub fn new() -> Result<Self, String> {
        let args: Vec<String> = env::args().collect();
        let ip_port = Self::parse_args(&args)?;

        let listener = TcpListener::bind(&ip_port)
            .map_err(|e| format!("Failed to start FatBoy: {}", e))?;

        Ok(Self {
            listener,
            http_config: Arc::new(HttpConfig::new()),
            cors_config: Arc::new(CorsConfig::new()),
            router: Arc::new(Router::new()),
        })
    }

    pub(crate) fn parse_args(args: &[String]) -> Result<String, String> {
        if args.len() < 3 {
            return Err(
                "Failed to start FatBoy: Missing IP address or port".to_string()
            );
        }

        Ok(format!("{}:{}", args[1], args[2]))
    }

    // HTTP configuration

    pub fn allow_methods<I>(mut self, methods: I) -> Self
    where
        I: IntoIterator<Item = HttpMethod>,
    {
        Arc::make_mut(&mut self.http_config).allow_methods(methods);
        self
    }


    pub fn allow_headers<I, S>(mut self, headers: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Arc::make_mut(&mut self.http_config).allow_headers(headers);
        self
    }

    // CORS configuration

    pub fn allow_origins<I, S>(mut self, origins: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Arc::make_mut(&mut self.cors_config).allow_origins(origins);
        self
    }

    pub fn cors_methods<I>(mut self, methods: I) -> Self
    where
        I: IntoIterator<Item = HttpMethod>,
    {
        Arc::make_mut(&mut self.cors_config).allow_methods(methods);
        self
    }

    pub fn cors_headers<I, S>(mut self, headers: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Arc::make_mut(&mut self.cors_config).allow_headers(headers);
        self
    }

    pub fn allow_credentials(mut self, allowed: bool) -> Self {
        Arc::make_mut(&mut self.cors_config).allow_credentials(allowed);
        self
    }

    // Router
    pub fn router(mut self, router: Router) -> Self {
        self.router = Arc::new(router);
        self
    }


    
    // Server execution
    pub fn run(&self) -> Result<(), Box<dyn Error>> {
        let pool = ThreadPool::new(2)?;

        banner::display(
            &self.listener.local_addr()?.to_string(),
            pool.worker_count(),
        );


        for stream in self.listener.incoming() {
            match stream {
                Ok(stream) => {
                    let http_config = Arc::clone(&self.http_config);
                    let cors_config = Arc::clone(&self.cors_config);
                    let router = Arc::clone(&self.router);

                    pool.execute(move || {
                        if let Err(error) = handle_connection(stream,&http_config, &cors_config,  &router) {
                            eprintln!("Failed to handle connection: {error}");
                        } else {
                            println!("Done");
                        }
                    })
                    .map_err(|error| {
                        IoError::new(
                            std::io::ErrorKind::BrokenPipe,
                            error.to_string(),
                        )
                    })?;
                }
                Err(error) => return Err(error.into()),
            }
        }

        Ok(())
    }
}