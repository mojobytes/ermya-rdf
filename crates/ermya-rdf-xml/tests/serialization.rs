use ermya_rdf_xml::{Limits, serialize};
use oxrdf::{BlankNode, Literal, NamedNode, Triple};

fn iri(value: &str) -> NamedNode {
    NamedNode::new(value).unwrap()
}

#[test]
fn type_iri_ending_in_slash_is_a_resource_not_a_tag() {
    let triples = [Triple::new(
        iri("https://example.test/s"),
        iri("http://www.w3.org/1999/02/22-rdf-syntax-ns#type"),
        iri("https://example.test/class/"),
    )];
    let xml = serialize(&triples, Limits::default()).unwrap();
    assert!(xml.contains("rdf:resource=\"https://example.test/class/\""));
    assert!(!xml.contains("<p:>"));
}

#[test]
fn output_limit_includes_escaping_and_document_envelope() {
    let triples = [Triple::new(
        iri("urn:s"),
        iri("urn:p"),
        Literal::new_simple_literal("<&\r\n\t"),
    )];
    let xml = serialize(&triples, Limits::default()).unwrap();
    assert!(xml.contains("&lt;&amp;&#xD;&#xA;&#x9;"));
    assert!(
        serialize(
            &triples,
            Limits {
                max_bytes: xml.len() - 1,
                ..Limits::default()
            }
        )
        .is_err()
    );
    assert_eq!(
        serialize(
            &triples,
            Limits {
                max_bytes: xml.len(),
                ..Limits::default()
            }
        )
        .unwrap(),
        xml
    );
    assert!(
        serialize(
            &triples,
            Limits {
                max_triples: 0,
                ..Limits::default()
            }
        )
        .is_err()
    );
}

#[test]
fn blank_node_labels_are_valid_xml_names_and_keep_identity() {
    let node = BlankNode::new("123").unwrap();
    let triples = [Triple::new(node.clone(), iri("urn:p"), node)];
    let xml = serialize(&triples, Limits::default()).unwrap();
    assert_eq!(xml.matches("rdf:nodeID=\"b0\"").count(), 2);
}

#[test]
fn invalid_xml_characters_and_unrepresentable_predicates_fail() {
    assert!(
        serialize(
            &[Triple::new(
                iri("urn:s"),
                iri("urn:p"),
                Literal::new_simple_literal("\u{1}")
            )],
            Limits::default()
        )
        .is_err()
    );
    for predicate in [
        "https://example.test/",
        "http://www.w3.org/1999/02/22-rdf-syntax-ns#li",
    ] {
        assert!(
            serialize(
                &[Triple::new(iri("urn:s"), iri(predicate), iri("urn:o"))],
                Limits::default()
            )
            .is_err()
        );
    }
}

#[test]
fn namespace_split_preserves_complete_percent_escape() {
    let triples = [Triple::new(
        iri("https://example.test/s"),
        iri("https://example.test/encoded/%2Fthing"),
        iri("https://example.test/o"),
    )];
    let xml = serialize(&triples, Limits::default()).unwrap();
    assert!(xml.contains("xmlns:p=\"https://example.test/encoded/%2F\""));
    assert!(
        serialize(
            &triples,
            Limits {
                max_depth: 2,
                ..Limits::default()
            }
        )
        .is_err()
    );
}
