#!/usr/bin/env python3
"""Check parsing and export round trips with a W3C rdf-tests tarball on stdin."""

import hashlib
import json
import re
import subprocess
import sys
import tarfile
from collections import Counter

from check_interop import BINARY, ROOT, decode, encode, reference

SUITE = "/rdf/rdf11/rdf-xml/"
BASE = "https://w3c.github.io/rdf-tests/rdf/rdf11/rdf-xml/"


def read_suite():
    files = {}
    with tarfile.open(fileobj=sys.stdin.buffer, mode="r|gz") as archive:
        for member in archive:
            if member.isfile() and SUITE in member.name:
                path = member.name.split(SUITE, 1)[1]
                files[path] = archive.extractfile(member).read()
    return files


def manifest_cases(manifest):
    """Read the entry list and the corresponding stanzas of the pinned manifest."""
    manifest = re.sub(r"(?m)^[ \t]*#.*$", "", manifest)
    entries = re.search(r"mf:entries\s*\(([^)]*)\)", manifest)[1]
    ids = re.findall(r"<#([^>]+)>", entries)
    if not ids or len(ids) != len(set(ids)) or re.sub(r"<#[^>]+>", "", entries).strip():
        raise ValueError("unexpected manifest entry list")

    stanzas = re.split(r"(?m)^<#([^>]+)>\s+a\s+rdft:(\w+)\s*;", manifest)
    cases = {
        case_id: (kind, body)
        for case_id, kind, body in zip(stanzas[1::3], stanzas[2::3], stanzas[3::3])
    }
    if len(cases) != (len(stanzas) - 1) // 3:
        raise ValueError("duplicate manifest case definitions")
    for case_id in ids:
        kind, body = cases[case_id]
        action, = re.findall(r"(?m)^\s*mf:action\s+<([^>]+)>", body)
        results = re.findall(r"(?m)^\s*mf:result\s+<([^>]+)>", body)
        if kind == "TestXMLEval" and len(results) == 1:
            yield case_id, action, results[0]
        elif kind == "TestXMLNegativeSyntax" and not results:
            yield case_id, action, None
        else:
            raise ValueError(f"{case_id}: unexpected manifest type or result: {kind}")


def codec(mode, base, data):
    return subprocess.run(
        [str(BINARY), mode, base], input=data, capture_output=True, cwd=ROOT, timeout=10
    )


def main():
    files = read_suite()
    manifest = files["manifest.ttl"]
    cases = list(manifest_cases(manifest.decode()))
    # Check that the oracle ignores blank labels but preserves literal spelling.
    original = '_:a <urn:p> "01"^^<http://www.w3.org/2001/XMLSchema#integer> .\n'
    renamed = original.replace("_:a", "_:b")
    queries = [
        ["iso", encode(original), encode(renamed)],
        ["iso", encode(original), encode(renamed.replace('"01"', '"1"'))],
    ]
    evaluated = []
    rows = []
    for case_id, action, expected in cases:
        base = BASE + action
        result = codec("parse", base, files[action])
        row = {"id": case_id, "kind": "negative" if expected is None else "evaluation"}
        rows.append(row)
        if result.returncode not in (0, 1):
            raise RuntimeError(f"{case_id}: codec exited with {result.returncode}: {result.stderr!r}")
        if expected is None:
            row["status"] = "pass" if result.returncode == 1 else "accepted_invalid"
        elif result.returncode == 1:
            row.update(status="rejected_valid", error=result.stderr.decode().strip())
        else:
            expected_graph = encode(files[expected].decode())
            queries.append(["iso", encode(result.stdout.decode()), expected_graph])
            evaluated.append((row, "status"))
            exported = codec("serialize", base, files[action])
            if exported.returncode != 0:
                row.update(round_trip="export_error", export_error=exported.stderr.decode().strip())
                continue
            reparsed = codec("parse", base, exported.stdout)
            if reparsed.returncode != 0:
                row.update(round_trip="reparse_error", export_error=reparsed.stderr.decode().strip())
                continue
            queries.append(["iso", encode(reparsed.stdout.decode()), expected_graph])
            evaluated.append((row, "round_trip"))

    comparisons = reference(queries)
    controls, comparisons = comparisons[:2], comparisons[2:]
    if controls != [["OK", "true"], ["OK", "false"]]:
        raise RuntimeError(f"graph comparison controls failed: {controls}")
    for (row, field), comparison in zip(evaluated, comparisons, strict=True):
        if comparison[0] != "OK" or comparison[1] not in ("true", "false"):
            raise RuntimeError(f"{row['id']}: graph comparison failed: {decode(comparison[1])}")
        row[field] = "pass" if comparison[1] == "true" else "different_graph"

    counts = {
        kind: dict(Counter(row["status"] for row in rows if row["kind"] == kind))
        for kind in ("evaluation", "negative")
    }
    counts["round_trip"] = dict(
        Counter(row.get("round_trip", "input_rejected") for row in rows if row["kind"] == "evaluation")
    )
    report = {
        "manifest_sha256": hashlib.sha256(manifest).hexdigest(),
        "binary_sha256": hashlib.sha256(BINARY.read_bytes()).hexdigest(),
        "counts": counts,
        "cases": rows,
    }
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
