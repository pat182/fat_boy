use fat_boy::server::FatBoyServer;

fn main() {

    let server = match FatBoyServer::new() {
        Ok(server) => server,
        Err(error) => {
            eprintln!("{}", error);
            return;
        }
    };
    
    if let Err(err) = server.run(){
        eprintln!("Server error: {err}");
    }
}

