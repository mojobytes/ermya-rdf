use ermya_rdf_xml::{Limits, parse};
use oxrdf::Term;
const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
fn document(content: &str) -> String {
    format!(
        "<rdf:RDF xmlns:rdf=\"{RDF}\" xmlns:e=\"https://example.test/\"><rdf:Description rdf:about=\"https://example.test/s\">{content}</rdf:Description></rdf:RDF>"
    )
}
fn rejected(input: &str, message: &str) {
    let error = parse(input, None, Limits::default()).unwrap_err();
    assert!(
        error
            .message
            .to_ascii_lowercase()
            .contains(&message.to_ascii_lowercase()),
        "expected {message}, got {error}"
    );
}
#[test]
fn raw_less_than_in_attributes_is_rejected_before_unescaping() {
    rejected(
        &document("<e:p rdf:parseType=\"Literal\"><x a=\"a<b\"/></e:p>"),
        "attribute",
    );
    assert!(
        parse(
            &document("<e:p rdf:parseType=\"Literal\"><x a=\"a&lt;b\"/></e:p>"),
            None,
            Limits::default()
        )
        .is_ok()
    );
}
#[test]
fn raw_cdata_terminator_is_invalid_but_entity_assembled_text_is_valid() {
    rejected(&document("<e:p>a]]>b</e:p>"), "]]>");
    let triples = parse(&document("<e:p>a]]&gt;b</e:p>"), None, Limits::default()).unwrap();
    let Term::Literal(value) = &triples[0].object else {
        panic!()
    };
    assert_eq!(value.value(), "a]]>b");
}
#[test]
fn processing_instruction_targets_follow_xml_name_grammar() {
    for target in ["1foo", "foo\u{a0}bar", "XML"] {
        rejected(
            &document(&format!("<e:p><?{target}?></e:p>")),
            "processing instruction",
        );
    }
    for target in ["valid", "a:b"] {
        assert!(
            parse(
                &document(&format!("<e:p><?{target} data?></e:p>")),
                None,
                Limits::default()
            )
            .is_ok()
        );
    }
}
#[test]
fn declaration_pseudoattributes_are_ordered_unique_and_closed() {
    for attrs in [
        "version=\"1.0\" standalone=\"invalid\"",
        "version=\"1.0\" foo=\"bar\"",
        "version=\"1.0\" version=\"1.1\"",
        "version=\"1.0\" standalone=\"yes\" encoding=\"UTF-8\"",
        "encoding=\"UTF-8\"",
        "version=\"1.1\"",
    ] {
        rejected(&format!("<?xml {attrs}?>{}", document("")), "declaration");
    }
    for attrs in [
        "version=\"1.0\"",
        "version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"",
        "version='1.0' standalone='no'",
    ] {
        assert!(
            parse(
                &format!("<?xml {attrs}?>{}", document("")),
                None,
                Limits::default()
            )
            .is_ok(),
            "{attrs}"
        );
    }
}

#[test]
fn xml_guards_use_otherwise_valid_rdf_documents() {
    let empty = document("");
    rejected(&format!("{empty}{empty}"), "multiple document elements");
    rejected(empty.strip_suffix("</rdf:RDF>").unwrap(), "unclosed");
    rejected(&format!("{empty}text"), "text outside");
    rejected(&document("<e:p>&unknown;</e:p>"), "unknown");
    rejected(
        &document("<e:p rdf:parseType=\"Literal\"><:a/></e:p>"),
        "QName",
    );
    rejected(
        &document("<e:p rdf:parseType=\"Literal\"><a xmlns:=\"https://example.test/\"/></e:p>"),
        "namespace declaration",
    );
    rejected(
        &document(
            "<e:p rdf:parseType=\"Literal\"><a xmlns:x=\"https://example.test/\" xmlns:y=\"https://example.test/\" x:p=\"1\" y:p=\"2\"/></e:p>",
        ),
        "duplicate expanded attribute",
    );
    rejected(
        &document(
            "<e:p rdf:parseType=\"Literal\"><a xmlns:xml=\"https://example.test/wrong\"/></e:p>",
        ),
        "namespace declaration",
    );
    rejected(&document("<e:p><!--x---></e:p>"), "comment");
}
#[test]
fn malformed_xml_errors_have_locations_after_eol_normalization() {
    let input = document("\r\n<e:p>a]]>b</e:p>");
    let error = parse(&input, None, Limits::default()).unwrap_err();
    assert_eq!(error.line, Some(2));
    assert!(error.column.is_some());
}

#[test]
fn attribute_separators_are_required_for_elements_and_declarations() {
    let declaration = format!("<?xml version=\"1.0\"encoding=\"UTF-8\"?>{}", document(""));
    rejected(&declaration, "whitespace separators");
    let element = document("").replace(
        "rdf:about=\"https://example.test/s\"",
        "rdf:about=\"https://example.test/s\"e:p=\"value\"",
    );
    rejected(&element, "whitespace separators");
    assert!(parse(&element.replace("\"e:p", "\" e:p"), None, Limits::default()).is_ok());
}
