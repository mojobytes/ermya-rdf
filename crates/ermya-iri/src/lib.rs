//! IRI reference resolution with RFC 3986 and RFC 3987 syntax.

use std::{fmt, net::Ipv6Addr};

/// Why an IRI reference could not be resolved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidReference,
    MissingBase,
    InvalidBase,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidReference => "invalid IRI reference",
            Self::MissingBase => "relative IRI requires a base",
            Self::InvalidBase => "base must be a valid absolute IRI",
        })
    }
}

impl std::error::Error for Error {}

struct Parts<'a> {
    scheme: Option<&'a str>,
    authority: Option<&'a str>,
    path: &'a str,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}
fn parts(value: &str) -> Parts<'_> {
    let (main, fragment) = value
        .split_once('#')
        .map_or((value, None), |(a, b)| (a, Some(b)));
    let (main, query) = main
        .split_once('?')
        .map_or((main, None), |(a, b)| (a, Some(b)));
    let (scheme, rest) = match main.find(':') {
        Some(i) if !main[..i].contains('/') => (Some(&main[..i]), &main[i + 1..]),
        _ => (None, main),
    };
    let (authority, path) = if let Some(rest) = rest.strip_prefix("//") {
        let i = rest.find('/').unwrap_or(rest.len());
        (Some(&rest[..i]), &rest[i..])
    } else {
        (None, rest)
    };
    Parts {
        scheme,
        authority,
        path,
        query,
        fragment,
    }
}

/// Resolves an IRI reference according to RFC 3986 §5.2 and RFC 3987.
/// Unicode characters and percent escapes are preserved.
///
/// A relative reference requires an absolute base IRI. An absolute reference
/// supplies its own scheme and may be resolved without a base.
///
/// # Errors
///
/// Returns an error for an invalid reference, a missing base, or an invalid
/// base used to resolve a relative reference.
pub fn resolve(reference: &str, base: Option<&str>) -> Result<String, Error> {
    let r = parts(reference);
    if !valid(&r) {
        return Err(Error::InvalidReference);
    }
    let (scheme, authority, path, query) = if let Some(scheme) = r.scheme {
        (scheme, r.authority, dots(r.path), r.query)
    } else {
        let b = parts(base.ok_or(Error::MissingBase)?);
        if !valid(&b) {
            return Err(Error::InvalidBase);
        }
        let scheme = b.scheme.ok_or(Error::InvalidBase)?;
        if r.authority.is_some() {
            (scheme, r.authority, dots(r.path), r.query)
        } else if r.path.is_empty() {
            (scheme, b.authority, b.path.to_owned(), r.query.or(b.query))
        } else {
            let merged = if r.path.starts_with('/') {
                r.path.to_owned()
            } else if b.authority.is_some() && b.path.is_empty() {
                format!("/{}", r.path)
            } else {
                format!(
                    "{}{}",
                    &b.path[..b.path.rfind('/').map_or(0, |i| i + 1)],
                    r.path
                )
            };
            (scheme, b.authority, dots(&merged), r.query)
        }
    };
    let mut result = format!("{scheme}:");
    if let Some(authority) = authority {
        result.push_str("//");
        result.push_str(authority);
    }
    result.push_str(&path);
    if let Some(query) = query {
        result.push('?');
        result.push_str(query);
    }
    if let Some(fragment) = r.fragment {
        result.push('#');
        result.push_str(fragment);
    }
    Ok(result)
}
fn dots(mut remaining: &str) -> String {
    let mut result = String::new();
    while !remaining.is_empty() {
        if let Some(rest) = remaining
            .strip_prefix("../")
            .or_else(|| remaining.strip_prefix("./"))
        {
            remaining = rest;
        } else if remaining.starts_with("/./") {
            remaining = &remaining[2..];
        } else if remaining == "/." {
            remaining = "/";
        } else if remaining.starts_with("/../") || remaining == "/.." {
            remaining = if remaining == "/.." {
                "/"
            } else {
                &remaining[3..]
            };
            result.truncate(result.rfind('/').unwrap_or(0));
        } else if remaining == "." || remaining == ".." {
            remaining = "";
        } else {
            let begin = usize::from(remaining.starts_with('/'));
            let end = remaining[begin..]
                .find('/')
                .map_or(remaining.len(), |i| begin + i);
            result.push_str(&remaining[..end]);
            remaining = &remaining[end..];
        }
    }
    result
}

fn valid(parts: &Parts<'_>) -> bool {
    parts.scheme.is_none_or(|scheme| {
        let mut bytes = scheme.bytes();
        bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
            && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    }) && parts.authority.is_none_or(valid_authority)
        && valid_component(parts.path, ":@/", false)
        && parts
            .query
            .is_none_or(|query| valid_component(query, ":@/?", true))
        && parts
            .fragment
            .is_none_or(|fragment| valid_component(fragment, ":@/?", false))
}

fn valid_authority(authority: &str) -> bool {
    let host_port = if let Some((userinfo, host_port)) = authority.rsplit_once('@') {
        if !valid_component(userinfo, ":", false) {
            return false;
        }
        host_port
    } else {
        authority
    };
    if let Some(literal) = host_port.strip_prefix('[') {
        let Some((address, suffix)) = literal.split_once(']') else {
            return false;
        };
        return (address.parse::<Ipv6Addr>().is_ok() || valid_ipvfuture(address))
            && (suffix.is_empty() || suffix.strip_prefix(':').is_some_and(valid_port));
    }
    let (host, port) = host_port
        .split_once(':')
        .map_or((host_port, None), |(host, port)| (host, Some(port)));
    valid_component(host, "", false) && port.is_none_or(valid_port)
}

fn valid_port(port: &str) -> bool {
    port.bytes().all(|byte| byte.is_ascii_digit())
}

fn valid_ipvfuture(address: &str) -> bool {
    address
        .strip_prefix(['v', 'V'])
        .and_then(|literal| literal.split_once('.'))
        .is_some_and(|(version, body)| {
            !version.is_empty()
                && version.bytes().all(|byte| byte.is_ascii_hexdigit())
                && !body.is_empty()
                && body.chars().all(|ch| ascii_component_char(ch) || ch == ':')
        })
}

fn valid_component(value: &str, extra: &str, allow_private: bool) -> bool {
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            if !(chars.next().is_some_and(|ch| ch.is_ascii_hexdigit())
                && chars.next().is_some_and(|ch| ch.is_ascii_hexdigit()))
            {
                return false;
            }
        } else if !(ascii_component_char(ch)
            || extra.contains(ch)
            || ucschar(ch)
            || (allow_private
                && matches!(ch, '\u{E000}'..='\u{F8FF}' | '\u{F0000}'..='\u{FFFFD}' | '\u{100000}'..='\u{10FFFD}')))
        {
            return false;
        }
    }
    true
}

fn ascii_component_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || "-._~!$&'()*+,;=".contains(ch)
}

fn ucschar(ch: char) -> bool {
    let value = u32::from(ch);
    matches!(value, 0xA0..=0xD7FF | 0xF900..=0xFDCF | 0xFDF0..=0xFFEF)
        || ((0x10000..=0xEFFFD).contains(&value)
            && !(0xE0000..=0xE0FFF).contains(&value)
            && value & 0xFFFF <= 0xFFFD)
}
