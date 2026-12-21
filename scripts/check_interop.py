#!/usr/bin/env python3
"""Directed graph equivalence checks against pinned test-only Apache Jena 6.4.0."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://example.test/docs/input.rdf"
RDF = "http://www.w3.org/1999/02/22-rdf-syntax-ns#"
BINARY = ROOT / "target/debug/examples/codec"

def encode(value): return base64.b64encode(value.encode()).decode()
def decode(value): return base64.b64decode(value).decode()
def wrapper(body): return f'<rdf:RDF xmlns:rdf="{RDF}" xmlns:e="https://example.test/">{body}</rdf:RDF>'

def reference(requests):
    home = Path(os.environ.get("JENA_HOME", Path.home() / ".local/share/apache-jena/apache-jena-6.4.0"))
    if not (home / "lib/jena-arq-6.4.0.jar").is_file():
        raise RuntimeError("Apache Jena 6.4.0 is required only for this check")
    command = ["java", "-Djavax.xml.accessExternalDTD=", "-Djavax.xml.accessExternalSchema=",
               "--class-path", str(home / "lib/*"), "dev-tools/RdfReference.java"]
    result = subprocess.run(command, cwd=ROOT, input="\n".join("\t".join(row) for row in requests)+"\n",
                            capture_output=True, text=True, timeout=90, check=True)
    rows = [line.removeprefix("RDF_REF\t").split("\t") for line in result.stdout.splitlines() if line.startswith("RDF_REF\t")]
    if len(rows) != len(requests): raise RuntimeError("reference response count mismatch")
    return rows

def codec(text, mode="parse"):
    return subprocess.run([str(BINARY),mode,BASE], cwd=ROOT, input=text,
                          capture_output=True, text=True, timeout=10)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    subprocess.run(["cargo","+1.88","build","--example","codec","--offline","--locked"],cwd=ROOT,check=True)
    control = '_:a <urn:p> _:b .\n_:b <urn:q> "01"^^<http://www.w3.org/2001/XMLSchema#integer> .\n'
    renamed = control.replace("_:a","_:x").replace("_:b","_:y")
    controls = reference([["iso",encode(control),encode(renamed)],
                          ["iso",encode(control),encode(renamed.replace('"01"','"1"'))]])
    assert controls == [["OK","true"],["OK","false"]], controls
    positive = {
        "relative_base": '<rdf:Description xml:base="../inner/" rdf:about=""><e:p rdf:resource="../object"/></rdf:Description>',
        "type_trailing_slash": '<rdf:Description rdf:about="https://example.test/s"><rdf:type rdf:resource="https://example.test/class/"/></rdf:Description>',
        "xml_literal": '<rdf:Description rdf:about="https://example.test/s"><e:p rdf:parseType="Literal"><br /></e:p></rdf:Description>',
        "xml_literal_reified": '<rdf:Description rdf:about="https://example.test/s"><e:p rdf:ID="claim" rdf:parseType="Literal"><br /></e:p></rdf:Description>',
        "explicit_xml_literal": f'<rdf:Description rdf:about="https://example.test/s"><e:p rdf:datatype="{RDF}XMLLiteral">&lt;br /&gt;</e:p></rdf:Description>',
        "typed_lexical": '<rdf:Description rdf:about="https://example.test/s"><e:p rdf:datatype="http://www.w3.org/2001/XMLSchema#integer">01</e:p></rdf:Description>',
        "language_and_escaping": '<rdf:Description rdf:about="https://example.test/s" xml:lang="ES"><e:p>a&#xD;&amp;&lt;é</e:p><e:q xml:lang="">plain</e:q></rdf:Description>',
        "collection_shared_blank": '<rdf:Description rdf:about="https://example.test/s"><e:p rdf:parseType="Collection"><rdf:Description rdf:nodeID="shared"/><rdf:Description rdf:about="https://example.test/o"/></e:p><e:q rdf:nodeID="shared"/></rdf:Description>',
        "resource_and_reification": '<rdf:Description rdf:about="https://example.test/s"><e:p rdf:ID="claim" rdf:parseType="Resource"><e:q rdf:resource="https://example.test/o"/></e:p></rdf:Description>',
        "property_attributes": '<rdf:Bag rdf:about="https://example.test/s" e:title="bag"><rdf:li rdf:resource="https://example.test/a"/><rdf:li rdf:resource="https://example.test/b"/><e:p rdf:resource="https://example.test/o" e:label="object"/></rdf:Bag>',
        "percent_encoded_predicate": '<rdf:Description rdf:about="https://example.test/s"><p:thing xmlns:p="https://example.test/encoded/%2F">v</p:thing></rdf:Description>',
    }
    negative = {
        "conflicting_subject": '<rdf:Description rdf:about="https://example.test/s" rdf:nodeID="a"/>',
        "duplicate_id": '<rdf:Description rdf:ID="same"/><rdf:Description rdf:ID="same"/>',
        "resource_with_content": '<rdf:Description><e:p rdf:resource="https://example.test/o">text</e:p></rdf:Description>',
        "undeclared_prefix": '<rdf:Description><unknown:p/></rdf:Description>',
    }
    inputs = {name:wrapper(body) for name,body in {**positive,**negative}.items()}
    references = reference([["parse",encode(text),encode(BASE)] for text in inputs.values()])
    results = []
    comparisons = []
    comparison_rows = []
    for (name,text), ref in zip(inputs.items(),references):
        own = codec(text)
        row = {"case":name,"reference_ok":ref[0]=="OK","codec_ok":own.returncode==0}
        results.append(row)
        if name in negative:
            row["status"] = "pass" if own.returncode else "accepted_invalid_input"
            row["reference_accepts_negative"] = ref[0]=="OK"
            continue
        if own.returncode or ref[0]!="OK":
            row.update(status="parse_error",error=own.stderr if own.returncode else decode(ref[1]));continue
        exported = codec(text,"serialize")
        inverse = codec(decode(ref[2]))
        if exported.returncode or inverse.returncode:
            row.update(status="roundtrip_error",error=exported.stderr+inverse.stderr);continue
        comparisons.append(["parse",encode(exported.stdout),encode(BASE)])
        comparison_rows.append((row,own.stdout,inverse.stdout,decode(ref[1])))
    forwards = reference(comparisons) if comparisons else []
    requests = []
    checked = []
    for (row,parsed,inverse,expected),forward in zip(comparison_rows,forwards):
        if forward[0]!="OK": row.update(status="export_error",error=decode(forward[1]));continue
        checked.append(row)
        requests.extend([["iso",encode(actual),encode(expected)] for actual in [parsed,inverse,decode(forward[1])]])
    equivalence = reference(requests) if requests else []
    for i,row in enumerate(checked):
        values = equivalence[i*3:i*3+3]
        row["equivalence"] = dict(zip(["parse","inverse","forward"],[value==["OK","true"] for value in values]))
        row["status"] = "pass" if all(row["equivalence"].values()) else "different_graph"
    sources = [ROOT / "Cargo.toml",ROOT / "Cargo.lock",*sorted((ROOT/"crates").rglob("*.rs")),Path(__file__).resolve(),ROOT/"dev-tools/RdfReference.java"]
    report = {"scope":"directed original fixtures; not full W3C corpus or Enterprise acceptance", "jena_version":"6.4.0", "jena_writer":{"format":"RDFXML_PLAIN","blockRules":"parseTypeLiteralPropertyElt"},
              "binary_sha256":hashlib.sha256(BINARY.read_bytes()).hexdigest(),
              "sources":{str(path.relative_to(ROOT)):hashlib.sha256(path.read_bytes()).hexdigest() for path in sources},
              "cases":results}
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps(results,indent=2))
    if any(row["status"]!="pass" for row in results): raise SystemExit(1)

if __name__ == "__main__": main()
