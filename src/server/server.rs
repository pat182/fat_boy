use std::{
    error::Error,
    io::Error as IoError,
    net::TcpListener,
    env,
};

use crate::thread_pool::ThreadPool;
use crate::server::handle_connection;

#[derive(Debug)]
pub struct FatBoyServer {
    listener: TcpListener,
}

impl FatBoyServer {
    
    pub fn new() -> Result<Self, String> {
        let args: Vec<String> = env::args().collect();
        let ip_port = Self::parse_args(&args)?;

        let listener = TcpListener::bind(&ip_port)
            .map_err(|e| format!("Failed to start Fatboy: {}", e))?;

        Ok(Self{
            listener
        })
    }
    
    pub(crate) fn parse_args(args: &[String]) -> Result<String, String> {
        if args.len() < 3 {
            return Err("Failed to start Fatboy: Missing IP address or port".to_string());
        }

        Ok(format!("{}:{}", args[1], args[2]))
    }

    pub fn run(&self) -> Result<(), Box<dyn Error>> {
        let pool = ThreadPool::new(2)?;

        for stream in self.listener.incoming() {
            match stream {
                Ok(stream) => {
                    pool.execute(move || {
                        if let Err(error) = handle_connection(stream) {
                            eprintln!("Failed to handle connection: {error}");
                        }else{
                            println!("Done");
                        }
                    }).map_err(|error| {
                        IoError::new(
                            std::io::ErrorKind::BrokenPipe,
                            error.to_string(),
                        )
                    })?;
                }

                Err(error) => {
                    return Err(error.into());
                }
            }
        }


        Ok(())
    }

}