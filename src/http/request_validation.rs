use std::net::{Ipv4Addr, Ipv6Addr};
pub fn is_valid_http_token(name: &str) -> bool {
    !name.is_empty() &&
    name.bytes().all(|byte| {
    byte.is_ascii_alphanumeric() ||
    b"!#$%&'*+-.^_`|~".contains(&byte)
    })
}
pub fn is_valid_header_value(value: &str) -> bool {
    value.chars().all(|ch| {
            ch == '\t' || !ch.is_control()
    })
}
pub fn is_valid_host_value(host: &str) -> bool {
    if host.is_empty() {
        return false;
    }
    // IPv6: [::1] or [::1]:8080
    if let Some(ipv6) = host.strip_prefix('[') {
        let Some((address, remainder)) = ipv6.split_once(']') else {
            return false;
        };

        if address.parse::<Ipv6Addr>().is_err() {
            return false;
        }

        return remainder.is_empty()
            || remainder
                .strip_prefix(':')
                .is_some_and(is_valid_port);
    }

    // Hostname or IPv4, optionally followed by a port.
    let hostname = match host.split_once(':') {
        Some((hostname, port)) => {
            if !is_valid_port(port) {
                return false;
            }

            hostname
        }
        None => host,
    };

    if hostname.is_empty() {
        return false;
    }

    // IPv4
    if hostname.parse::<Ipv4Addr>().is_ok() {
        return true;
    }

    // Reject malformed numeric IPv4 addresses.
    if hostname.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && hostname.contains('.')
    {
        return false;
    }

    // DNS hostname (allow trailing dot).
    let hostname = hostname.strip_suffix('.').unwrap_or(hostname);

    if hostname.is_empty() || hostname.len() > 253 {
        return false;
    }

    hostname.split('.').all(|label| {
        let bytes = label.as_bytes();

        !bytes.is_empty()
            && bytes.len() <= 63
            && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
            && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
            && bytes.iter().all(|b| {
                b.is_ascii_alphanumeric() || *b == b'-'
            })
    })
}

fn is_valid_port(port: &str) -> bool {
    !port.is_empty()
        && port.bytes().all(|b| b.is_ascii_digit())
        && port.parse::<u16>().is_ok()
}