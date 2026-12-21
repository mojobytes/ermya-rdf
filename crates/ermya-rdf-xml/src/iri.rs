use crate::Error;
use oxrdf::NamedNode;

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

/// RFC 3986 section 5.2 resolution, retaining Unicode IRI characters.
pub(crate) fn resolve(reference: &str, base: Option<&str>) -> Result<String, Error> {
    let r = parts(reference);
    let (scheme, authority, path, query) = if let Some(scheme) = r.scheme {
        (scheme, r.authority, dots(r.path), r.query)
    } else {
        let b = parts(base.ok_or_else(|| Error::new("relative IRI requires a base"))?);
        let scheme = b
            .scheme
            .ok_or_else(|| Error::new("base IRI must be absolute"))?;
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
    NamedNode::new(&result).map_err(|e| Error::new(e.to_string()))?;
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

#[cfg(test)]
mod tests {
    use super::resolve;
    #[test]
    fn rfc3986_resolution_examples() {
        let base = Some("http://a/b/c/d;p?q");
        for (reference, expected) in [
            ("g:h", "g:h"),
            ("g", "http://a/b/c/g"),
            ("./g", "http://a/b/c/g"),
            ("g/", "http://a/b/c/g/"),
            ("/g", "http://a/g"),
            ("//g", "http://g"),
            ("?y", "http://a/b/c/d;p?y"),
            ("g?y", "http://a/b/c/g?y"),
            ("#s", "http://a/b/c/d;p?q#s"),
            ("g#s", "http://a/b/c/g#s"),
            ("", "http://a/b/c/d;p?q"),
            (".", "http://a/b/c/"),
            ("..", "http://a/b/"),
            ("../g", "http://a/b/g"),
            ("../../g", "http://a/g"),
            ("../../../g", "http://a/g"),
            ("/./g", "http://a/g"),
            ("/../g", "http://a/g"),
            ("g/./h", "http://a/b/c/g/h"),
            ("g/../h", "http://a/b/c/h"),
            ("g?y/../x", "http://a/b/c/g?y/../x"),
            ("g#s/../x", "http://a/b/c/g#s/../x"),
            ("http:g", "http:g"),
            ("é", "http://a/b/c/é"),
        ] {
            assert_eq!(resolve(reference, base).unwrap(), expected, "{reference}");
        }
    }
}
