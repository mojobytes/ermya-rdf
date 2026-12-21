# ermya-rdf

Independent MIT-licensed Rust RDF libraries. The first crate is
`ermya-rdf-xml`, an original RDF/XML codec under development.

The current package is unpublished. Its name and API may change before its
first release. It does not depend on ErmyaGraph or `oxrdfxml`.

The existing `oxrdf` data model and `quick-xml` XML tokenizer are reused.
Future model and Turtle crates are possibilities, not workspace placeholders.

Run `cargo +1.88 test --workspace --offline --locked`.

The API currently exposes `parse(input, base_iri, Limits)` and
`serialize(triples, Limits)`. Both return a complete result or `Error`.

Directed interoperability checks use the separately installed Apache Jena
6.4.0 (Java 21 or compatible), exclusively for testing:

```sh
python3 scripts/check_interop.py --output docs/evidence/directed-interop.json
```

This is not yet a claim of full RDF/XML conformance or Enterprise integration.

See `docs/implementation.md` for scope and acceptance gates.
