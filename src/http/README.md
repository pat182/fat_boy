# FatBoy — HTTP Request Parser

This document describes the current implementation of `Request` in `request.rs`.

## Overview

`Request` parses an incoming HTTP/1.0 or HTTP/1.1 request from any type that implements Rust's `BufRead` trait.

The parser reads the request in three stages:

1. Request line
2. Headers
3. Message body

If parsing or validation fails, the parser returns an `std::io::Error`.

## Request structure

```rust
pub struct Request {
    pub(crate) method: String,
    pub(crate) target: String,
    pub(crate) version: String,
    pub(crate) headers: HashMap<String, String>,
    pub(crate) body: Vec<u8>,
}
```

| Field | Description |
|---|---|
| `method` | HTTP method token, such as `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, `OPTIONS`, or `QUERY` |
| `target` | Requested resource target |
| `version` | HTTP version (`HTTP/1.0` or `HTTP/1.1`) |
| `headers` | Request headers, stored with lowercase names |
| `body` | Raw request body bytes |

## Parsing flow

`Request::new()` calls these methods in order:

```text
Request::new()
   ├── read_request_line()
   ├── read_headers()
   └── read_body()
```

### 1. Request line

The request line has this general format:

```http
METHOD /resource HTTP/1.1
```

Current validation:

- Reads the line using `fill_buf()` and `consume()`.
- Enforces the request-line size limit.
- Requires CRLF (`\r\n`) line termination.
- Requires exactly three parts separated by single spaces.
- Rejects empty method, target, or version.
- Accepts only `HTTP/1.0` and `HTTP/1.1`.
- Validates the method using the HTTP token character rules.

#### HTTP token validation

`is_valid_http_token()` checks that a token is non-empty and contains only ASCII letters, digits, or permitted punctuation.

The same validator is used for:

- HTTP method names.
- Header field names.

This checks syntax, not whether FatBoy supports the method. Method recognition is handled separately by `http_method()` and `HttpMethod`.

### 2. Headers

Headers are read one line at a time.

Current validation:

- Requires CRLF line endings.
- Rejects malformed header lines that do not contain a colon.
- Requires valid UTF-8 for header lines.
- Validates header names using `is_valid_http_token()`.
- Converts header names to lowercase.
- Trims leading and trailing spaces and tabs from values.
- Rejects control characters in values, except horizontal tab (`\t`).
- Enforces the per-header value size limit.
- Rejects duplicate header names.
- Enforces the total header size limit.
- Enforces the maximum header count.
- Requires a `Host` header for HTTP/1.1 requests.
- Validates the `Host` header value.

Host value validation supports:

- DNS hostnames (e.g., `example.com`).
- IPv4 addresses (e.g., `127.0.0.1`).
- Bracketed IPv6 addresses (e.g., `[::1]`).
- Optional ports (e.g., `example.com:8080` or `[::1]:8080`).
- Port values from `0` to `65535`.

Header names are lowercased before insertion, so duplicate names with different casing are also rejected (for example, `Host` and `host`).

### 3. Request body

The body length is determined by `Content-Length`.

Current behavior:

- Rejects all requests containing `Transfer-Encoding`.
- If `Content-Length` is present, requires a non-empty value containing only ASCII digits.
- Rejects values that cannot be parsed as `usize`.
- Rejects bodies larger than the configured maximum.
- Reads exactly the declared number of bytes.
- Treats a missing `Content-Length` as a zero-length body.

Chunked transfer encoding is currently unsupported.

## Validation module

HTTP validation helpers are maintained separately in `request_validation.rs`.

Current validation functions:

| Function | Purpose |
|---|---|
| `is_valid_http_token()` | Validates HTTP token syntax for methods and header names |
| `is_valid_header_value()` | Rejects prohibited control characters while allowing horizontal tabs |
| `is_valid_host_value()` | Validates Host values, including DNS hostnames, IPv4, IPv6, and optional ports |
| `is_valid_port()` | Validates numeric port values within the `u16` range; used internally by Host validation |

## Configured limits

| Constant | Current limit | Purpose |
|---|---:|---|
| `MAX_REQUEST_LINE_SIZE` | 8 KB | Maximum request-line size |
| `MAX_HEADER_VALUE_SIZE` | 8 KB | Maximum individual header value size |
| `MAX_HEADER_SIZE` | 32 KB | Maximum combined header section size |
| `MAX_HEADER_COUNT` | 100 | Maximum number of headers |
| `MAX_BODY_SIZE` | 10 MB | Maximum request body size |

The total header size includes the terminating blank line (`\r\n`).

## Public accessors

| Method | Purpose |
|---|---|
| `http_method()` | Converts the parsed method string into a supported `HttpMethod`; returns an error for an unsupported method |
| `target()` | Returns the request target |
| `version()` | Returns the HTTP version |
| `header(name)` | Looks up a header without requiring the caller to lowercase its name |
| `body()` | Returns the request body as a byte slice |

## Current validation status

### Implemented

- Request-line size limit
- CRLF enforcement
- Request-line separator validation
- HTTP version validation
- HTTP method token syntax validation
- Header-name token syntax validation
- Header-value control-character validation
- Header-value size limit
- Total header size limit
- Header count limit
- Duplicate header rejection
- HTTP/1.1 `Host` header presence validation
- Host header value validation
  - DNS hostname validation
  - IPv4 address validation
  - Bracketed IPv6 address validation
  - Optional port validation (0–65535)
- Strict `Content-Length` validation
- `Transfer-Encoding` rejection
- Request body size limit
- Exact body reading

### Not yet implemented

- **Request-target validation:** The parser extracts the target but does not yet validate the syntax of the different request-target forms.

## Scope notes

- This parser currently supports HTTP/1.0 and HTTP/1.1 only.