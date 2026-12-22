# RDF/XML 1.1 conformance map

**Specification** · [RDF 1.1 XML Syntax, W3C Recommendation, 25 February 2014](https://www.w3.org/TR/2014/REC-rdf-syntax-grammar-20140225/).
**Implementation baseline** · `ermya-rdf-xml 0.1.2`, commit
`caea861652575761c3c83a7a7f3d2b68fba5f2c6), reviewed 2026-12-22.

The map uses the numbered sections of the dated Recommendation. **Implemented**
means the listed behavior exists in the baseline and has the cited evidence.
**Partial** means the implementation covers some cases or a related area
still lacks verification. **Gap** means a probe or code inspection identified
a concrete discrepancy. **Pending** means a requirement or API boundary
still needs review. **Informative / outside API** marks features that do not
count toward conformance of the standalone codec.

The baseline passed [166 W3C cases](implementation.md#rdfxml-11-coverage-2026-12-22).
The table tracks behaviors individually. Each open row needs its own
verification before it can count toward satisfying the Recommendation.

## Parsing and grammar

| RDF/XML 1.1 section | Behavior | Status | Implementation and evidence |
|---|---|---|---|
| §5.1, §7.2.2–7.2.7 | RDF namespace and role-specific exclusions for syntax and obsolete terms | Implemented | [Parser checks](../crates/ermya-rdf-xml/src/parser.rs#L401), plus the W3C `rdfms-rdf-names-use`, `rdf-ns-prefix-confusion` and `rdfms-abouteach` cases. |
| §5.1 | Reject namespace IRIs formed by appending characters to the RDF namespace IRI | Gap | [Namespace validation](../crates/ermya-rdf-xml/src/xml.rs#L265) accepts a property whose namespace is the RDF namespace IRI followed by `extra`. [Observed result](implementation.md#rdfxml-11-coverage-2026-12-22). |
| §5.1 | Process unknown RDF vocabulary names normally and issue the recommended warning | Partial | A probe with `<rdf:unknown>value</rdf:unknown>` emitted the expected predicate without a diagnostic. The warning is a `SHOULD`. The [public API](../crates/ermya-rdf-xml/src/parser.rs#L68) exposes triples or an error. |
| §5.2, §7.2.23, §7.2.34 | Allocate blank nodes, share document-local `rdf:nodeID` values and require NCNames | Implemented | [Blank node handling](../crates/ermya-rdf-xml/src/parser.rs#L138) and tests for [shared blank nodes](../crates/ermya-rdf-xml/tests/parsing.rs#L138) and [invalid node IDs](../crates/ermya-rdf-xml/tests/parsing.rs#L230). |
| §5.3, §6.1.1–6.1.2, §7.2.32 | Resolve IRIs using document and inherited `xml:base`, including relative paths and empty or fragment references | Implemented | [Scope](../crates/ermya-rdf-xml/src/parser.rs#L17), [IRI resolver](../crates/ermya-rdf-xml/src/iri.rs), [base test](../crates/ermya-rdf-xml/tests/parsing.rs#L68) and W3C `xmlbase` cases. |
| §5.4, §7.2.22, §7.2.34 | Validate `rdf:ID` as NCName and enforce uniqueness for each ID and in-scope base pair | Partial | [Parser](../crates/ermya-rdf-xml/src/parser.rs#L128) checks NCNames and uniqueness by resolved IRI. The W3C ID cases pass. Equivalence of the resolved-IRI key and the specified pair across base edge cases is pending. |
| §6, §6.2 | Read well-formed XML, validate QNames and reject duplicate expanded XML attributes | Partial | [XML reader](../crates/ermya-rdf-xml/src/xml.rs#L27), [QName checks](../crates/ermya-rdf-xml/src/xml.rs#L265) and [well-formedness tests](../crates/ermya-rdf-xml/tests/xml_well_formedness.rs). Full XML 1.0 and Namespaces audit is pending. |
| §6, §6.2 | Omit processing instructions and comments from RDF events while preserving applicable XML literal content | Implemented | [XML reader](../crates/ermya-rdf-xml/src/xml.rs#L118) retains these items for [XML literal rendering](../crates/ermya-rdf-xml/src/xml_literal.rs). Ordinary RDF element traversal skips them. [XML literal test](../crates/ermya-rdf-xml/tests/parsing.rs#L125). |
| §6, §6.2 | Omit elements with reserved XML names outside XML literals | Gap | [Child traversal](../crates/ermya-rdf-xml/src/parser.rs#L388) passes the reserved name through. An empty `<xmlnewthing/>` after a valid property caused the document to fail. [Observed result](implementation.md#rdfxml-11-coverage-2026-12-22). |
| §6.1.2 | Omit attributes with reserved XML names after processing `xml:base` and `xml:lang` | Implemented | [Attribute filter](../crates/ermya-rdf-xml/src/parser.rs#L374), [W3C regression and case-insensitive controls](../crates/ermya-rdf-xml/tests/parsing.rs#L17). |
| §6.1.2, §6.1.8–6.1.9 | Inherit and clear `xml:lang` for text and property attributes independently of typed literals | Implemented | [Literal creation](../crates/ermya-rdf-xml/src/parser.rs#L51), [language and datatype test](../crates/ermya-rdf-xml/tests/parsing.rs#L90) and W3C `rdfms-xmllang-test` cases. |
| §6.1.4 | Accept legacy unqualified `ID`, `about`, `resource`, `parseType` and `type` | Gap | [RDF name conversion](../crates/ermya-rdf-xml/src/parser.rs#L44) rejects all five. [Observed results](implementation.md#rdfxml-11-coverage-2026-12-22). |
| §6.1.4 | Reject two XML attributes on the same element that map to the same RDF IRI | Gap | [Attribute collection](../crates/ermya-rdf-xml/src/parser.rs#L374) overwrites the first value. The probe below produced one triple with `"second"`. This also needs a check for qualified and legacy names when legacy support is added. |
| §6.1.4–6.1.5, §6.1.8–6.1.9 | Normalize XML text and attributes, resolve predefined entities and character references, and retain resulting literal lexical strings | Implemented | [XML reader](../crates/ermya-rdf-xml/src/xml.rs#L56), [normalization test](../crates/ermya-rdf-xml/tests/parsing.rs#L175) and W3C character-model cases. DTD-dependent processing is tracked under input policies. |
| §7.2.1, §7.2.8–7.2.10 | Parse `rdf:RDF` with zero or more node elements and the permitted single node without a wrapper | Implemented | [Parser entry](../crates/ermya-rdf-xml/src/parser.rs#L68) and W3C `rdf-element-not-mandatory-test001` and `rdf-node-element-test001`. |
| §7.2.11, §7.2.24 | Parse `rdf:Description` and typed nodes with `rdf:about`, `rdf:ID`, `rdf:nodeID` or generated subjects | Implemented | [Node parser](../crates/ermya-rdf-xml/src/parser.rs#L152), [grammar rejection tests](../crates/ermya-rdf-xml/tests/parsing.rs#L230) and W3C node and ID cases. |
| §7.2.11, §7.2.25 | Parse property attributes including `rdf:type` as an IRI-valued object | Implemented | [Property attributes](../crates/ermya-rdf-xml/src/parser.rs#L190), [property-attribute test](../crates/ermya-rdf-xml/tests/parsing.rs#L161) and W3C `rdfms-empty-property-elements` cases. |
| §7.2.12–7.2.15 | Handle property lists, inter-element whitespace and a single nested resource node | Implemented | [Property traversal](../crates/ermya-rdf-xml/src/parser.rs#L212), [nested node branch](../crates/ermya-rdf-xml/src/parser.rs#L312) and W3C `rdfms-identity-anon-resources` cases. |
| §7.2.16, §7.2.21, §7.2.27 | Parse plain, language-tagged and typed literals, including empty lexical forms | Implemented | [Literal branches](../crates/ermya-rdf-xml/src/parser.rs#L296), [lexical preservation test](../crates/ermya-rdf-xml/tests/parsing.rs#L90) and W3C `datatypes` and empty-property cases. |
| §7.2.17, §7.2.28, §7.2.33 | Preserve XML content under `rdf:parseType="Literal"` | Implemented | [XML literal renderer](../crates/ermya-rdf-xml/src/xml_literal.rs) and [directed tests](../crates/ermya-rdf-xml/tests/parsing.rs#L107). §7.2.17 labels the XMLLiteral algorithm non-normative. |
| §7.2.18, §7.2.29 | Expand `rdf:parseType="Resource"` to a blank node with properties | Implemented | [Resource branch](../crates/ermya-rdf-xml/src/parser.rs#L251) and [resource and reification test](../crates/ermya-rdf-xml/tests/parsing.rs#L138). |
| §7.2.19, §7.2.30 | Expand `rdf:parseType="Collection"` into ordered `rdf:first` and `rdf:rest` triples terminated by `rdf:nil`, including empty collections | Implemented | [Collection expansion](../crates/ermya-rdf-xml/src/parser.rs#L347), [shared-node test](../crates/ermya-rdf-xml/tests/parsing.rs#L138) and W3C `rdfms-seq-representation` cases. |
| §7.2.20, §7.2.31 | Treat other `rdf:parseType` values as `Literal` | Implemented | [Fallback branch](../crates/ermya-rdf-xml/src/parser.rs#L246). On a property containing `<x/>`, probes with `Future` and `Literal` produced identical XMLLiteral triples. |
| §7.2.21, §7.2.25–7.2.26 | Read empty resource properties using `rdf:resource`, `rdf:nodeID` or property attributes on an implicit blank node | Implemented | [Empty property branch](../crates/ermya-rdf-xml/src/parser.rs#L301), [property-attribute test](../crates/ermya-rdf-xml/tests/parsing.rs#L161) and W3C `rdfms-empty-property-elements` cases. |
| §7.3 | Reify a statement using a property's `rdf:ID` | Implemented | [Reification](../crates/ermya-rdf-xml/src/parser.rs#L323) and [reification test](../crates/ermya-rdf-xml/tests/parsing.rs#L138). |
| §7.4 | Expand `rdf:li` per parent to `rdf:_1`, `rdf:_2`, and so on without using explicit ordinal properties to advance the counter | Implemented | [Ordinal handling](../crates/ermya-rdf-xml/src/parser.rs#L212), [ordinal test](../crates/ermya-rdf-xml/tests/parsing.rs#L161) and W3C container cases. |

## Serialization

| RDF/XML 1.1 section | Behavior | Status | Implementation and evidence |
|---|---|---|---|
| §8 with §7.2.8–7.2.16, §7.2.21 | Emit an RDF/XML graph document with IRI and blank subjects and objects, language tags and explicit datatypes | Implemented | [Serializer](../crates/ermya-rdf-xml/src/serializer.rs#L16), [serialization tests](../crates/ermya-rdf-xml/tests/serialization.rs) and 126 corpus round trips. The writer emits explicit graph terms. Abbreviations are covered by parsing rows. |
| §8, §6 | Split predicates into legal QNames and reject unrepresentable XML characters and predicates | Implemented | [QName selection and escaping](../crates/ermya-rdf-xml/src/serializer.rs#L58), [negative and percent-escape tests](../crates/ermya-rdf-xml/tests/serialization.rs#L71). |
| §8, §7.2.2–7.2.4 | Reject forbidden RDF/XML property names | Implemented | [Reserved predicate check](../crates/ermya-rdf-xml/src/serializer.rs#L38) and [negative tests](../crates/ermya-rdf-xml/tests/serialization.rs#L71). |
| §8 with §5.1 | Choose namespace bindings that obey the RDF namespace restriction | Gap | [QName selection](../crates/ermya-rdf-xml/src/serializer.rs#L58) emits the RDF namespace IRI followed by `extra/` when serializing a predicate ending in `#extra/value`. |
| §8 | Handle the published edition's restriction on serializing graphs with `rdf:HTML` | Gap | [Literal writer](../crates/ermya-rdf-xml/src/serializer.rs#L91) serialized the datatype explicitly when given an escaped HTML literal. The dated Recommendation lists such graphs among those RDF/XML cannot serialize. |
| §8 | Preserve the RDF graph across independent readers | Partial | The directed [Jena evidence](evidence/2026-12-21-directed-interop.json) uses an independent reader. The 126 [corpus round trips](implementation.md#rdfxml-11-coverage-2026-12-22) reparse with the same codec and compare the resulting graph to the oracle. |

## Input policies and scope

| RDF/XML 1.1 section | Behavior | Status | Implementation and evidence |
|---|---|---|---|
| §6, [XML 1.0](https://www.w3.org/TR/xml/) | Map an XML Infoset when the original document has a DTD | Pending | The [XML reader](../crates/ermya-rdf-xml/src/xml.rs#L151) rejects all DTDs. The [empty DTD test](../crates/ermya-rdf-xml/tests/parsing.rs#L261) verifies the restriction. Conformance implications of the input policy remain open. |
| §5.5–6, [XML 1.0](https://www.w3.org/TR/xml/) | Handle source encodings and resource limits | Pending | [Parse](../crates/ermya-rdf-xml/src/parser.rs#L60) receives decoded UTF-8 text through `&str`. Both entry points impose explicit limits. Whether conformance covers the complete byte-to-graph path and how limit failures are declared remain open. |
| §4, §9, Appendix C | Media type and filename conventions, SVG extraction and example schemas | Informative / outside API | The codec reads one RDF/XML document and exports a UTF-8 string. Media handling and host container extraction belong to callers. The Recommendation marks §9 and Appendix C as non-normative. |

## Attribute collision probe

With the existing example codec built at the baseline, the following valid
XML has two distinct expanded XML names that concatenate to the same
RDF property IRI. RDF/XML §6.1.4 forbids that collision.

```bash
cargo +1.88.0 run --quiet --example codec --locked --offline -- parse <<'XML'
<rdf:Description xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                 xmlns:a="urn:example:" xmlns:b="urn:example:b"
                 rdf:about="urn:s" a:bar="first" b:ar="second"/>
XML
```

In 0.1.2 the command exits successfully and emits
`<urn:s> <urn:example:bar> "second" .`
