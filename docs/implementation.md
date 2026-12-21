# Original RDF/XML codec

Decision: develop an independent implementation under MIT. No fork or copied
implementation of oxrdfxml. Keep oxrdf and oxttl in Enterprise until a concrete
need justifies replacing them. The initial name is ermya-rdf-xml.

## Delivery

1. Independent workspace, explicit limits and bounded RDF/XML serialization.
2. XML input validation, namespace/base/language scope, original RDF/XML parser.
3. Directed tests for RDF abbreviations, collections, reification, XMLLiteral,
   malformed documents, resource limits and the three known regressions.
4. Independent quality review and Jena test-only interoperability checks.
5. Enterprise integration preserving its API and transactional import contract.
6. Full acceptance corpus only after both #90 and #91 correction reviews pass.

No release, remote repository creation or crates.io publication is authorized
by this initialization. Enterprise continues using its pinned provider until
the replacement passes the integration gates.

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

## Local implementation status

Parser and serializer implemented; independent review findings corrected.
The full W3C corpus and Enterprise integration remain pending. Only targeted
original fixtures have been run in this repository. No remote CI has run.

Reproducible Enterprise dependency distribution must be agreed before changing
its Cargo dependency or Docker build. No path outside the Docker build context
is introduced by this initialization.
