use ermya_iri::{Error, resolve};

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
        ("g?y#s", "http://a/b/c/g?y#s"),
        (";x", "http://a/b/c/;x"),
        ("g;x", "http://a/b/c/g;x"),
        ("g;x?y#s", "http://a/b/c/g;x?y#s"),
        ("", "http://a/b/c/d;p?q"),
        (".", "http://a/b/c/"),
        ("./", "http://a/b/c/"),
        ("..", "http://a/b/"),
        ("../", "http://a/b/"),
        ("../g", "http://a/b/g"),
        ("../..", "http://a/"),
        ("../../", "http://a/"),
        ("../../g", "http://a/g"),
        ("../../../g", "http://a/g"),
        ("../../../../g", "http://a/g"),
        ("/./g", "http://a/g"),
        ("/../g", "http://a/g"),
        ("g.", "http://a/b/c/g."),
        (".g", "http://a/b/c/.g"),
        ("g..", "http://a/b/c/g.."),
        ("..g", "http://a/b/c/..g"),
        ("./../g", "http://a/b/g"),
        ("./g/.", "http://a/b/c/g/"),
        ("g/./h", "http://a/b/c/g/h"),
        ("g/../h", "http://a/b/c/h"),
        ("g;x=1/./y", "http://a/b/c/g;x=1/y"),
        ("g;x=1/../y", "http://a/b/c/y"),
        ("g?y/./x", "http://a/b/c/g?y/./x"),
        ("g?y/../x", "http://a/b/c/g?y/../x"),
        ("g#s/./x", "http://a/b/c/g#s/./x"),
        ("g#s/../x", "http://a/b/c/g#s/../x"),
        ("http:g", "http:g"),
    ] {
        assert_eq!(resolve(reference, base).unwrap(), expected, "{reference}");
    }
}

#[test]
fn accepts_iri_syntax_without_normalizing_unicode_or_percent_escapes() {
    for (reference, base, expected) in [
        (
            "../caf%C3%A9",
            "https://例.example/街/店/",
            "https://例.example/街/caf%C3%A9",
        ),
        (
            "?q=\u{e000}",
            "https://例.example",
            "https://例.example?q=\u{e000}",
        ),
        (
            "//[2001:db8::1]:8080/x",
            "https://例.example",
            "https://[2001:db8::1]:8080/x",
        ),
        ("//[V1.a:b]/x", "https://例.example", "https://[V1.a:b]/x"),
        (
            "a//b/%2e%2e/c",
            "https://例.example",
            "https://例.example/a//b/%2e%2e/c",
        ),
        ("#", "https://例.example/?#old", "https://例.example/?#"),
        ("?", "https://例.example/?old#old", "https://例.example/?"),
    ] {
        assert_eq!(resolve(reference, Some(base)).unwrap(), expected);
    }
    assert_eq!(resolve("urn:例:é", None).unwrap(), "urn:例:é");
}

#[test]
fn rejects_malformed_references_and_bases() {
    let base = Some("https://example.org/a/");
    for reference in [
        "1bad:scheme",
        "é:scheme",
        "a b",
        "a\\b",
        "a/%",
        "a/%2g",
        "x#y#z",
        "x/\u{e000}",
        "x#\u{e000}",
        "x/\u{1ffff}",
        "//host:abc",
        "//[::1",
        "//[::1]extra",
        "//[v1.]",
        "//u@v@host",
    ] {
        assert_eq!(
            resolve(reference, base),
            Err(Error::InvalidReference),
            "{reference}"
        );
    }
    assert_eq!(resolve("relative", None), Err(Error::MissingBase));
    assert_eq!(
        resolve("relative", Some("also/relative")),
        Err(Error::InvalidBase)
    );
    assert_eq!(
        resolve("relative", Some("https://example.org/%gg")),
        Err(Error::InvalidBase)
    );
    assert_eq!(
        resolve("https://example.org", Some("unused invalid base")).unwrap(),
        "https://example.org"
    );
}
