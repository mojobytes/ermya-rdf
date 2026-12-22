# Original RDF/XML codec

Decision: develop an independent implementation under MIT. No fork or copied
implementation of oxrdfxml. Keep oxrdf and oxttl in Enterprise until a concrete
need justifies replacing them. The initial name is ermya-rdf-xml.

## Conformance objective

The codec must conform to the normative requirements of the
[RDF/XML 1.1 Recommendation](https://www.w3.org/TR/rdf-syntax-grammar/).
Acceptance requires a traceable inventory of applicable requirements for
parsing and serialization, with evidence for each. The W3C corpus supplies
regression evidence. Requirements beyond the corpus need their own checks.
Track each behavior in the [RDF/XML 1.1 conformance map](rdfxml-conformance.md).

The findings in RDF/XML 1.1 coverage remain open. The audit must also check
the current input and resource policies against the Recommendation and
record any incompatibilities.

## Delivery

1. Independent workspace, explicit limits and bounded RDF/XML serialization.
2. XML input validation, namespace/base/language scope, original RDF/XML parser.
3. Directed tests for RDF abbreviations, collections, reification, XMLLiteral,
   malformed documents, resource limits and the three known regressions.
4. Independent quality review and Jena test-only interoperability checks.
5. Enterprise integration preserving its API and transactional import contract.
6. Full acceptance corpus only after both #90 and #91 correction reviews pass.

Enterprise continues using its pinned provider until the replacement passes
the integration gates.

## Contract

Input/output: RDF 1.1 graphs represented by oxrdf triples. Dataset selection
and persistence belong to callers. Parsers return a complete graph or an error;
there are no writes or network resolution inside the codec.

Limits default to 16 MiB, 100000 triples and XML depth 128. DTDs and external
entities are rejected. RDF/XML serialization cannot represent predicates
without an XML QName decomposition; those produce explicit errors.

RDF type objects are always serialized as resource values, never XML element
names. Explicitly typed XML literals retain their lexical form. parseType Literal uses exclusive namespace rendering with comments. Directed
tests distinguish this from explicit typed literals. RDF 1.1 section 7.2.17
is non-normative; passing these cases is not full conformance certification.

## References

- https://www.w3.org/TR/rdf-syntax-grammar/
- https://www.w3.org/TR/xmlbase/
- https://www.w3.org/TR/xml/
- https://www.w3.org/TR/xml-names/
- https://www.rfc-editor.org/rfc/rfc3986#section-5

## Reference writer configuration

Jena's default RDF/XML writer can convert explicitly typed XMLLiteral strings
to parseType Literal, changing their lexical form on reparse. Directed tests
use RDFXML_PLAIN with blockRules=parseTypeLiteralPropertyElt so that the
reference round trip preserves RDF literal identity. The input parser is
unchanged. This is a documented writer option:
https://jena.apache.org/documentation/io/rdfxml-output.html

## Implementation status

`ermya-rdf-xml` [0.1.2](https://crates.io/crates/ermya-rdf-xml/0.1.2) shipped
from `caea861652575761c3c83a7a7f3d2b68fba5f2c6`. It includes the W3C
regression for XML-reserved attributes from
[issue #1](https://github.com/mojobytes/ermya-rdf/issues/1). GitHub Actions
[validated and published](https://github.com/mojobytes/ermya-rdf/actions/runs/51037890384)
the release. Rust 1.88.0 passed formatting, Clippy, all 30 workspace tests
and package verification. The issue is closed as completed.

Enterprise integration and its reproducible dependency distribution remain
pending. The integration gates in Delivery apply to Enterprise acceptance.

## RDF/XML 1.1 coverage, 2026-12-22

The parser passed **166/166 active cases (100%)** in the W3C RDF/XML 1.1
[manifest pinned at `d974697`](https://github.com/w3c/rdf-tests/blob/d974697f2cb7015e49cbb8e53d35579ad7ede1e3/rdf/rdf11/rdf-xml/manifest.ttl).
Apache Jena 6.4.0 independently read the manifest as Turtle and counted 166
RDF list entries. The test runner supplies each action URL as the document
base. Jena compares the output with the expected graph by isomorphism,
including blank nodes and exact literal lexical forms.

| Check | Passed |
|---|---:|
| Parse and compare with the expected graph | 126/126 |
| Reject negative syntax cases | 40/40 |
| Serialize, reparse with the same codec and compare with the W3C graph | 126/126 |

The manifest SHA-256 is `027679cf7d460cdc401ccf2aab3546dfbdfad64badcdd15f225948f5643f6370`.
The tested debug codec SHA-256 is `5466c1dfe48ea5b789f7698f25a18133092aefd6443ff05fb7ee6e2d393e2ee6`.
Run the following commands from the repository root with the Jena installation
used by the directed interoperability check.

```bash
cargo +1.88.0 build --example codec --locked --offline
set -o pipefail
curl --fail --location --silent --show-error \
  https://codeload.github.com/w3c/rdf-tests/tar.gz/d974697f2cb7015e49cbb8e53d35579ad7ede1e3 \
  | python3 -B scripts/check_w3c_rdfxml.py
```

The pass rate measures the W3C corpus. Coverage of the full recommendation
requires a separate inventory of normative requirements and their tests.
Targeted probes through the same codec reproduced the following gaps.

| Requirement | Probe and observed result |
|---|---|
| [§6.1.4](https://www.w3.org/TR/rdf-syntax-grammar/#section-attribute-node) maps five legacy unqualified attributes to RDF names. | `about`, `ID` and `type` on `rdf:Description`, and `resource` and `parseType` on a property, each failed with `RDF names require a namespace`. The control with `rdf:resource` produced its expected triple. |
| [§6](https://www.w3.org/TR/rdf-syntax-grammar/#section-Data-Model) omits elements with reserved XML names from RDF element events. | Adding an empty `<xmlnewthing/>` after a valid property caused the document to fail with `RDF names require a namespace`. |
| [§5.1](https://www.w3.org/TR/rdf-syntax-grammar/#section-Namespace) forbids namespaces obtained by appending characters to the RDF namespace IRI. | A property bound to the RDF namespace IRI followed by `extra` produced a triple using that namespace. |

The codec also deliberately rejects every DTD, including an empty
`<!DOCTYPE rdf:RDF>`. That input policy is part of the current contract.
The round-trip result establishes graph preservation for the 126 evaluation
fixtures. Independent writer interoperability remains covered by the directed
Jena checks.

## Session cleanup, 2026-12-22

`cargo-sweep` 0.8.0 inspected only the Cargo build tree for this workspace.
Both `cargo sweep --dry-run --time 5` and `cargo sweep --time 5` used the
resolved workspace root. Neither reported eligible artifacts at the
2026-12-17 10:54:59 UTC cutoff. The inventory counted 2,876 files and
855,844,055 bytes. Zero files and zero bytes were reclaimed.
Historical quality reviews and validation evidence remain in place.
