use ermya_rdf_xml::{Limits, parse, parse_with_guard, serialize};
use oxrdf::{Literal, NamedNode, Term, Triple};
const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
fn document(body: &str) -> String {
    format!("<rdf:RDF xmlns:rdf=\"{RDF}\" xmlns:e=\"https://example.test/\">{body}</rdf:RDF>")
}
fn graph(body: &str) -> Vec<Triple> {
    parse(
        &document(body),
        Some("https://example.test/docs/input.rdf"),
        Limits::default(),
    )
    .unwrap()
}

#[test]
fn w3c_unrecognised_xml_attributes_test002() {
    let input = include_str!("fixtures/w3c/unrecognised-xml-attributes/test002.rdf");
    let base =
        "https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-xml/unrecognised-xml-attributes/test002.rdf";
    let triples = parse(input, Some(base), Limits::default()).unwrap();

    assert_eq!(
        triples,
        [Triple::new(
            NamedNode::new("http://example.org/thing").unwrap(),
            NamedNode::new("http://example.org/schema#prop1").unwrap(),
            Literal::new_simple_literal("stuff"),
        )]
    );
}

#[test]
fn mixed_case_reserved_unprefixed_attributes_are_ignored() {
    let triples = graph(r#"<rdf:Description rdf:about="urn:s" XmLnewthing="value"/>"#);
    assert!(triples.is_empty());
}

#[test]
fn attributes_with_mixed_case_reserved_prefixes_are_ignored() {
    let triples = graph(
        r#"<rdf:Description rdf:about="urn:s" xmlns:XmLext="https://example.test/extension/" XmLext:flag="value"/>"#,
    );
    assert!(triples.is_empty(), "{triples:?}");
}

#[test]
fn xml_at_the_start_of_a_nonreserved_prefixed_local_name_is_kept() {
    let triples = graph(r#"<rdf:Description rdf:about="urn:s" e:xmlnewthing="value"/>"#);
    assert_eq!(
        triples,
        [Triple::new(
            NamedNode::new("urn:s").unwrap(),
            NamedNode::new("https://example.test/xmlnewthing").unwrap(),
            Literal::new_simple_literal("value"),
        )]
    );
}

#[test]
fn ordinary_unprefixed_attributes_are_rejected() {
    let input = document(r#"<rdf:Description rdf:about="urn:s" newthing="value"/>"#);
    let error = parse(&input, None, Limits::default()).unwrap_err();
    assert_eq!(error.message, "RDF names require a namespace");
}

#[test]
fn external_base_and_nested_relative_xml_base() {
    let triples = graph(
        "<rdf:Description xml:base=\"../inner/\" rdf:about=\"\"><e:p rdf:resource=\"../object\"/></rdf:Description>",
    );
    assert_eq!(
        triples[0].subject.to_string(),
        "<https://example.test/inner/>"
    );
    assert_eq!(
        triples[0].object.to_string(),
        "<https://example.test/object>"
    );
    assert!(
        parse(
            &document("<rdf:Description rdf:about=\"\"/>"),
            None,
            Limits::default()
        )
        .is_err()
    );
}
#[test]
fn inherited_language_can_be_reset_and_datatype_preserves_lexical_value() {
    let triples = graph(
        "<rdf:Description rdf:about=\"urn:s\" xml:lang=\"ES\"><e:p>hola</e:p><e:q xml:lang=\"\">plain</e:q><e:n rdf:datatype=\"http://www.w3.org/2001/XMLSchema#integer\">01</e:n></rdf:Description>",
    );
    for (triple, language, value) in [
        (&triples[0], Some("es"), "hola"),
        (&triples[1], None, "plain"),
        (&triples[2], None, "01"),
    ] {
        let Term::Literal(literal) = &triple.object else {
            panic!("expected literal")
        };
        assert_eq!(literal.language(), language);
        assert_eq!(literal.value(), value);
    }
}
#[test]
fn xml_literal_canonicalization_does_not_change_explicit_typed_literals() {
    let triples = graph(&format!(
        "<rdf:Description rdf:about=\"urn:s\"><e:p rdf:parseType=\"Literal\"><br /></e:p><e:q rdf:datatype=\"{RDF}XMLLiteral\">&lt;br /&gt;</e:q></rdf:Description>"
    ));
    let Term::Literal(a) = &triples[0].object else {
        panic!()
    };
    let Term::Literal(b) = &triples[1].object else {
        panic!()
    };
    assert_eq!(a.value(), "<br></br>");
    assert_eq!(b.value(), "<br />");
    assert_eq!(
        a.datatype(),
        NamedNode::new(format!("{RDF}XMLLiteral")).unwrap()
    );
}
#[test]
fn xml_literal_keeps_used_namespaces_and_canonical_attribute_order() {
    let triples = graph(
        "<rdf:Description rdf:about=\"urn:s\"><e:p rdf:parseType=\"Literal\"><e:tag z=\"2\" a=\"1\"><!--note--><![CDATA[a<b]]></e:tag></e:p></rdf:Description>",
    );
    let Term::Literal(value) = &triples[0].object else {
        panic!()
    };
    assert_eq!(
        value.value(),
        "<e:tag xmlns:e=\"https://example.test/\" a=\"1\" z=\"2\"><!--note-->a&lt;b</e:tag>"
    );
}
#[test]
fn collection_resource_reification_and_shared_blank_nodes() {
    let triples = graph(
        "<rdf:Description rdf:about=\"urn:s\"><e:items rdf:parseType=\"Collection\"><rdf:Description rdf:nodeID=\"shared\"/><rdf:Description rdf:about=\"urn:last\"/></e:items><e:child rdf:parseType=\"Resource\"><e:link rdf:nodeID=\"shared\"/></e:child><e:statement rdf:ID=\"claim\" rdf:resource=\"urn:o\"/></rdf:Description>",
    );
    assert_eq!(triples.len(), 12);
    let first = triples
        .iter()
        .find(|t| t.predicate.as_str() == format!("{RDF}first"))
        .unwrap();
    let link = triples
        .iter()
        .find(|t| t.predicate.as_str() == "https://example.test/link")
        .unwrap();
    assert_eq!(first.object, link.object);
    assert_eq!(
        triples
            .iter()
            .filter(|t| t.subject.to_string() == "<https://example.test/docs/input.rdf#claim>")
            .count(),
        4
    );
}
#[test]
fn ordinal_properties_and_property_attributes() {
    let triples = graph(
        "<rdf:Bag rdf:about=\"urn:s\" e:title=\"bag\"><rdf:li rdf:resource=\"urn:a\"/><rdf:li rdf:resource=\"urn:b\"/><e:p rdf:resource=\"urn:o\" e:label=\"object\"/></rdf:Bag>",
    );
    assert_eq!(triples.len(), 6);
    assert!(
        triples
            .iter()
            .any(|t| t.predicate.as_str() == format!("{RDF}_2"))
    );
    assert!(triples.iter().any(|t| t.subject.to_string() == "<urn:o>"
        && t.predicate.as_str() == "https://example.test/label"));
}
#[test]
fn entity_and_line_ending_normalization_preserves_character_references() {
    let triples = graph(
        "<rdf:Description rdf:about=\"urn:s\" e:a=\"a\t&#x9;b\r\nc\"><e:p>a\r\nb&#xD;&amp;<![CDATA[<]]></e:p></rdf:Description>",
    );
    let values: Vec<_> = triples
        .iter()
        .map(|t| {
            let Term::Literal(value) = &t.object else {
                panic!()
            };
            value.value()
        })
        .collect();
    assert!(values.contains(&"a \tb c"));
    assert!(values.contains(&"a\nb\r&<"));
}
#[test]
fn limits_reject_whole_documents() {
    let input = document("<rdf:Description rdf:about=\"urn:s\"><e:p>v</e:p></rdf:Description>");
    assert!(
        parse(
            &input,
            None,
            Limits {
                max_bytes: input.len() - 1,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert!(
        parse(
            &input,
            None,
            Limits {
                max_triples: 0,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert!(
        parse(
            &input,
            None,
            Limits {
                max_depth: 2,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert!(parse(&input, Some("relative"), Limits::default()).is_err());
}
#[test]
fn malformed_xml_and_invalid_rdf_are_rejected() {
    for body in [
        "<rdf:Description rdf:about=\"urn:s\" rdf:nodeID=\"a\"/>",
        "<rdf:Description rdf:ID=\"same\"/><rdf:Description rdf:ID=\"same\"/>",
        "<rdf:Description><e:p rdf:resource=\"urn:o\">text</e:p></rdf:Description>",
        "<rdf:Description><e:p rdf:datatype=\"urn:type\"><e:child/></e:p></rdf:Description>",
        "<rdf:Description><e:p rdf:parseType=\"Resource\" rdf:resource=\"urn:o\"/></rdf:Description>",
        "<rdf:Description rdf:nodeID=\"1bad\"/>",
        "<rdf:Description><rdf:Description/></rdf:Description>",
    ] {
        assert!(
            parse(
                &document(body),
                Some("https://example.test/doc"),
                Limits::default()
            )
            .is_err(),
            "{body}"
        );
    }
}
#[test]
fn serializer_preserves_named_nodes_and_explicit_literals() {
    let triples = graph(&format!(
        "<rdf:Description rdf:about=\"urn:s\"><rdf:type rdf:resource=\"https://example.test/class/\"/><e:p rdf:datatype=\"{RDF}XMLLiteral\">&lt;br /&gt;</e:p></rdf:Description>"
    ));
    let xml = serialize(&triples, Limits::default()).unwrap();
    assert_eq!(parse(&xml, None, Limits::default()).unwrap(), triples);
}

#[test]
fn dtd_is_rejected_even_without_any_entity_use() {
    let input = format!("<!DOCTYPE rdf:RDF>{}", document(""));
    let error = parse(&input, None, Limits::default()).unwrap_err();
    assert!(error.message.contains("DTD"));
}

#[test]
fn emits_property_attributes_in_expanded_name_order() {
    let triples =
        graph(r#"<rdf:Description rdf:about="urn:s" e:z="last" e:a="first" e:m="middle"/>"#);
    let names = triples
        .iter()
        .map(|triple| triple.predicate.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        [
            "https://example.test/a",
            "https://example.test/m",
            "https://example.test/z"
        ],
    );
}

#[test]
fn guard_rejection_stops_emission_without_returning_a_graph() {
    let source = document(
        r#"<rdf:Description rdf:about="urn:s"><e:a>one</e:a><e:b>two</e:b><e:c>three</e:c></rdf:Description>"#,
    );
    let mut seen = Vec::new();
    let error = parse_with_guard(&source, None, Limits::default(), |triple| {
        seen.push(triple.predicate.as_str().to_owned());
        if seen.len() == 2 {
            return Err("caller budget exhausted".into());
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(error.message, "caller budget exhausted");
    assert_eq!(seen, ["https://example.test/a", "https://example.test/b"]);
}
