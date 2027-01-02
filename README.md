# 🦀 FatBoy

FatBoy is a learning project focused on Rust systems programming, aimed at refreshing and strengthening programming fundamentals and concepts (shaking off the rust(pun intended)).

The project aims to evolve into a lightweight, reusable HTTP framework built from the ground up using Rust.

## Current Features

- TCP listener using Rust's standard library.
- Configurable IP address and port.
- Custom thread pool for concurrent connection handling.
- HTTP request parsing.
- HTTP response construction.
- Application-defined route registration.
- HTTP method and path-based routing.
- Configurable HTTP methods and headers.
- Configurable CORS policies.
- Unit tests.

## Project Structure

```text
fat_boy/
├── src/
│   ├── http/
│   ├── router/
│   ├── server/
│   ├── thread_pool/
│   ├── lib.rs
│   └── main.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

*The project structure is subject to change as development progresses.*

## Requirements

- Rust
- Cargo

## Building

```bash
cargo build
```

## Running the Server

Run FatBoy with an IP address and port:

```bash
cargo run -- 127.0.0.1 8080
```

## Running Tests

```bash
cargo test
```

## Development Goals

- [x] Implement a basic thread pool.
- [x] Add thread pool unit tests.
- [x] Accept TCP connections.
- [x] Parse HTTP requests.
- [x] Generate HTTP responses.
- [x] Handle concurrent client connections.
- [x] Implement graceful server shutdown.
- [x] Implement basic HTTP routing.
- [x] Support application-defined request handlers.
- [x] Implement configurable CORS.
- [x] Implement HTTP request body parsing.
- [ ] Expand HTTP and router test coverage.
- [ ] Improve error handling.
- [ ] Implement logging infrastructure.
- [ ] Prepare initial crates.io release.


## Readme

- [HTTP](src/http/README.md) — HTTP request parsing, validation, and response handling.