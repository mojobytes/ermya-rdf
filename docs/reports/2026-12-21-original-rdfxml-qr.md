# Original RDF/XML codec quality review

## Resumen ejecutivo

Local review complete for `ermya-rdf-xml` 0.1.0, original MIT implementation.
Rust source revision: `0ef1f3e`. The only subsequent package change adds the MIT
license file to the package manifest; no Rust source changed after validation.
Two independent reviewers confirmed their corrected findings. This establishes
readiness for integration work, not full RDF/XML conformance, Enterprise
acceptance, publication or deployment.

## Contratos y evidencia

| Contract | Producer and consumer | Evidence and status |
| --- | --- | --- |
| Complete graph or error; no storage or network effects | Public parse API to caller | `tests/parsing.rs`: 11 passing tests exercise actual parser, limits, DTD rejection, bases and RDF productions. Demonstrated for directed cases. |
| RDF identity through serialization | Triple slice to RDF/XML reader | `tests/serialization.rs`: 5 passing tests; Jena comparison checks graph isomorphism, lexical literal identity and blank nodes. Demonstrated for directed cases. |
| XML well-formedness before RDF interpretation | quick-xml events to internal XML tree | `tests/xml_well_formedness.rs`: 7 passing tests, valid controls and diagnostic assertions. Four initial regression tests failed before corrections. |
| Relative IRI resolution | External/internal base to RDF named nodes | `src/iri.rs:120`: one test covering RFC3986 examples and Unicode. Demonstrated for listed examples. |
| Test reference preserves explicit XMLLiteral lexical values | Jena writer to independent parser | Documented `blockRules=parseTypeLiteralPropertyElt`; 11 positive cases pass parse, inverse and forward equivalence. Four negative cases rejected locally. Jena accepts duplicate ID, recorded explicitly rather than overriding the normative expectation. |
| Reproducible distribution | Package to future Enterprise builds | Package listing includes LICENSE; publication disabled. Enterprise dependency mechanism and integration remain pending. |

Paths in this table are relative to `crates/ermya-rdf-xml`, except Jena evidence.
The 24 Rust tests, formatting and Clippy all pass with Rust 1.88, offline and
locked dependencies. No substitutes replace the codec in these tests.
Comparator controls distinguish blank-node renaming from a changed typed-literal
lexical value. All 15 directed interoperability cases pass.

Evidence is recorded in `docs/evidence/2026-12-21-validation.json`,
`2026-12-21-directed-interop.json`, `2026-12-21-xml-guards-red.json` and
`2026-12-21-dtd-mutation.json` in that directory. The latter removes the DTD
rejection arm: the dedicated otherwise-valid RDF test fails with an unexpected
successful result; restoring the arm passes. An initial harness invocation
selected a different XML test that does not cover DTDs; the corrected selector
and actual RED/GREEN output are recorded. Original source was restored.
The initial package-list failure was missing HEAD in the new repository;
it succeeds after the initial local commit. Missing homepage/repository metadata
remains a warning because no remote or publication has been configured.

`docs/evidence/2026-12-21-artifact-sha256.json` records source and evidence hashes.
The interoperability report independently records the tested source hashes;
all 15 recorded source hashes were checked against the final files.

## Arquitectura: SOLID y Clean Architecture

Dependency path: caller -> public parse/serialize -> RDF productions or writer
-> private XML/IRI helpers; quick-xml is an internal tokenizer and oxrdf is the
explicit, approved public term model. There is no server, registry or persistence
capability in this crate. Jena is confined to the external test adapter.

- SRP supported: XML guards (`src/xml.rs:27`), RDF productions
  (`src/parser.rs:68`), IRI resolution and serialization have separate modules.
  A tokenizer change stays behind the XML module, but must preserve its guards.
- OCP supported for the current fixed RDF/XML contract. No demonstrated need
  for a configurable provider abstraction or empty future crates.
- LSP not applicable to interchangeable implementations: no provider hierarchy.
  Substitution for Enterprise's current codec remains unverified until real
  atomic-import, limits and API integration tests run.
- ISP supported: two public operations and explicit Limits/Error types
  (`src/lib.rs`), with no storage or administration capability exposed.
- DIP: oxrdf is deliberately part of the public contract; replacing it would
  change that contract and require approval. quick-xml remains encapsulated.
  Jena cannot enter the production Rust dependency graph through this setup.

Concrete simplification completed: a single normalized document owner replaces
two independent end-of-line normalization allocations (`src/parser.rs:75`).
The bounded DOM still has memory overhead proportional to input; no constant
memory or measured peak-RSS claim is made. Sharing the bounded output helper
between serialization and XMLLiteral rendering does not require another public
interface. Full-corpus and Enterprise boundary fitness remain unverified.

## Hallazgos

All locations below refer to final source under `crates/ermya-rdf-xml`.
The independent reviewers found items 1-7; the coordinator found item 8 during
package validation. All are corrected.

1. **Raw less-than in attributes**: `src/xml.rs:59`. The tokenizer accepted
   malformed attribute text. Reject raw `<` before entity decoding; a valid
   `&lt;` control still parses. Corrected and tested.
2. **Raw CDATA terminator in character data**: `src/xml.rs:88`. Reject raw
   `]]>` while allowing its entity-assembled equivalent. Corrected and tested.
3. **Processing-instruction target grammar**: `src/xml.rs:128`. Validate XML
   Name syntax and reserved `xml`, splitting only on XML whitespace. Corrected;
   valid names and invalid numeric/non-XML-whitespace targets are tested.
4. **Incomplete XML declaration validation**: `src/xml.rs:211`. Validate
   pseudoattribute order, uniqueness, allowed keys and values. Corrected with
   positive and negative declaration tests.
5. **Incidental failures in malformed-XML tests**:
   `tests/xml_well_formedness.rs:92`. Use otherwise-valid RDF fixtures and
   diagnostic assertions so namespace failure cannot mask the target guard.
   Corrected; dedicated DTD mutation proves rejection is exercised.
6. **Duplicate line-ending normalization**: `src/parser.rs:75`. Use one Cow
   owner, borrowed for unchanged input, shared by XML reading and error
   locations. Corrected and covered by normalized-line diagnostics.
7. **Missing whitespace between attributes**: `src/xml.rs:163`. Add an
   attribute-separator guard for both elements and XML declarations; tokenizer
   permissiveness must not accept adjacent attributes. Corrected; reviewer
   reran invalid and valid declaration probes.
8. **License text missing from package listing**: `Cargo.toml:7`. The root
   LICENSE did not enter the nested crate's package. Add
   `license-file = "../../LICENSE"`; final package listing contains LICENSE.

## Calidad de Tests (Kripteia)

Actual final scan: 98/100, 24 tests across 4 files. File scores: IRI 80,
parsing 99, serialization 100, XML well-formedness 99. Raw output is retained
in `docs/evidence/2026-12-21-kripteia.txt`.

The lowest-scoring RFC table test calls production `resolve` inside its loop;
Kripteia's no-production-call claim is a false positive. Its assertion/setup
ratio counts the independent reference examples as setup. Literal constants
are independent expected values, not copied production calculations. Rust
`unwrap` in tests panics with the error; it does not silently discard failure.
Some direct assertions have only Rust's default diagnostics, which limits
failure context but does not hide failed assertions. Case-table guards include
input context. Neither the score nor these observations establish full coverage.

## Análisis de Seguridad (Kripteia Security)

The executed security scan reports `No security issues found.` Raw output is
in the same evidence file. This is a scoped static result, not a proof of
absence of vulnerabilities. Manual inspection confirms DTD rejection, no entity
network resolver, explicit byte/triple/depth limits and forbidden unsafe code.
Fuzzing and peak-memory measurements were not performed.

## Métricas

- Reviewed scope: 20 tracked implementation, test, adapter and documentation
  files from the initial commit, plus generated evidence and this report.
- Rust production modules: 7; lines per module: parser 417, XML 321, serializer
  158, IRI 151 (including its unit test), XMLLiteral 97, API 62, names 19.
- Production external dependencies: 2. Public operations: 2. No new provider
  abstraction, service or runtime administrative capability.
- Findings: 8, corrected. Read-only reviewer edits: 0. Coordinator implemented
  the authorized corrections separately from the reviewers' passes.
- Thermos correctness: `/root/original_xml_correctness`, completed initial
  review and follow-up checks on final Rust source; no new final-delta findings.
- Thermos maintainability: `/root/original_xml_maintainability`, completed
  independent review and confirmed both of its corrections by inspection.
- Antislop audit: README, implementation notes, comments and report checked.
  R-16 PASS: no generic marketing copy. R-17/R-36/C-5 PASS: test counts reference
  executed evidence; no invented conformance, performance or security guarantees.
  UI rules not applicable: no user interface or visual assets in scope.
- Pending: reproducible Enterprise distribution and integration, Enterprise
  transaction/limit regressions, complete W3C/XMP corpus after both #90/#91
  correction reviews, remote CI and performance measurements. No release,
  remote repository, push, tag or deployment was performed.
