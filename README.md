# FatBoy

FatBoy is a learning project focused on re-understanding the fundamentals of HTTP servers, TCP networking, concurrency(multi-threaded approach), and Rust systems programming.

## Current Features

- TCP listener using Rust's standard library.
- Configurable IP address and port.
- Custom thread pool for handling concurrent connections.
- Basic error handling.
- Unit tests for thread pool behavior.

## Project Structure

```text
fat_boy/
├── src/
│   ├── main.rs
│   └── ...
├── Cargo.toml
├── Cargo.lock
└── README.md
```

*The project structure is subject to change as development progresses.*

## Requirements

- Rust
- Cargo

## Getting Started

Clone the repository:

```bash
git clone https://github.com/YOUR_USERNAME/fat_boy.git
cd fat_boy
```

Build the project:

```bash
cargo build
```

Run the tests:

```bash
cargo test
```

## Running the Server

Run FatBoy with an IP address and port:

```bash
cargo run -- 127.0.0.1 8080
```

## Development Goals

- [x] Implement a basic thread pool.
- [x] Add thread pool unit tests.
- [x] Accept TCP connections.
- [ ] Parse HTTP requests.
- [ ] Generate HTTP responses.
- [x] Handle concurrent client connections.
- [x] Implement graceful server shutdown.
- [ ] Improve error handling.

## License

This project is currently unlicensed.