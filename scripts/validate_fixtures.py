#!/usr/bin/env python3
"""Validate fixtures/benchmarks/*.json against schemas.

Resolves cross-schema $ref URLs by mapping the bench-arena.dev base URI
to the local schemas/ directory so validation works offline.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
SCHEMAS_DIR = ROOT / "schemas"
FIXTURES_DIR = ROOT / "fixtures" / "benchmarks"

BASE_URI = "https://bench-arena.dev/schemas/"
LOCAL_PREFIX = "local://"


def load_schema_files() -> dict[str, dict]:
    out: dict[str, dict] = {}
    for sp in sorted(SCHEMAS_DIR.glob("*.schema.json")):
        uri = LOCAL_PREFIX + sp.name
        out[uri] = json.loads(sp.read_text())
    return out


def _resolve_pointer(doc: object, frag: str) -> object:
    if not frag or frag == "/":
        return doc
    parts = frag.lstrip("/").split("/")
    cur: object = doc
    for p in parts:
        p = p.replace("~1", "/").replace("~0", "~")
        if isinstance(cur, dict):
            if p not in cur:
                raise KeyError(f"missing pointer segment {p!r} in {frag!r}")
            cur = cur[p]
        elif isinstance(cur, list):
            cur = cur[int(p)]
        else:
            raise KeyError(f"cannot descend into scalar at {p!r}")
    return cur


def inline_refs(node, schemas: dict[str, dict], seen: frozenset = frozenset()) -> object:
    if isinstance(node, dict):
        if "$ref" in node and isinstance(node["$ref"], str):
            ref = node["$ref"]
            if ref.startswith(BASE_URI):
                target_uri = LOCAL_PREFIX + ref[len(BASE_URI):]
            elif ref.startswith(LOCAL_PREFIX):
                target_uri = ref
            elif ref.startswith("#"):
                # Same-document ref; resolve against the nearest enclosing base URI in `seen`.
                if not seen:
                    return node
                base = next(iter(seen))
                frag = ref[1:]
                target = _resolve_pointer(schemas[base], frag)
                inlined = inline_refs(target, schemas, seen)
                siblings = {k: inline_refs(v, schemas, seen) for k, v in node.items() if k != "$ref"}
                if siblings and isinstance(inlined, dict):
                    return {**inlined, **siblings}
                return inlined
            else:
                return node
            base, _, frag = target_uri.partition("#")
            if base not in schemas:
                raise KeyError(f"unknown ref: {ref}")
            if base in seen:
                return {"$ref": ref}
            target = schemas[base]
            if frag:
                target = _resolve_pointer(target, frag)
            inlined = inline_refs(target, schemas, seen | {base})
            siblings = {k: inline_refs(v, schemas, seen) for k, v in node.items() if k != "$ref"}
            if siblings and isinstance(inlined, dict):
                return {**inlined, **siblings}
            return inlined
        return {k: inline_refs(v, schemas, seen) for k, v in node.items()}
    if isinstance(node, list):
        return [inline_refs(x, schemas, seen) for x in node]
    return node


def validate_file(fixture_path: Path, targets: dict[str, Path], schemas: dict[str, dict]) -> tuple[bool, list[str]]:
    fixture = json.loads(fixture_path.read_text())
    errors: list[str] = []
    for label, schema_path in targets.items():
        schema = json.loads(schema_path.read_text())
        schema = inline_refs(schema, schemas)
        validator = Draft202012Validator(schema)

        if label == "benchmark":
            instance = fixture.get("benchmark", fixture)
            for err in validator.iter_errors(instance):
                path = "/".join(str(p) for p in err.absolute_path) or "<root>"
                errors.append(f"[benchmark] {err.message} at {path}")
        elif label == "item":
            items = fixture.get("items", [])
            if not items:
                items = [fixture]
            for idx, item in enumerate(items):
                for err in validator.iter_errors(item):
                    path = "/".join(str(p) for p in err.absolute_path) or "<root>"
                    errors.append(f"[item #{idx} id={item.get('id', '?')}] {err.message} at {path}")
    return (not errors), errors


def main() -> int:
    if not FIXTURES_DIR.exists():
        print(f"missing fixtures dir: {FIXTURES_DIR}", file=sys.stderr)
        return 2

    fixture_paths = sorted(FIXTURES_DIR.glob("*.json"))
    if not fixture_paths:
        print(f"no fixtures in {FIXTURES_DIR}", file=sys.stderr)
        return 2

    targets = {
        "benchmark": SCHEMAS_DIR / "benchmark.schema.json",
        "item": SCHEMAS_DIR / "benchmark-item.schema.json",
    }
    schemas = load_schema_files()

    rc = 0
    for fp in fixture_paths:
        ok, errors = validate_file(fp, targets, schemas)
        with fp.open() as f:
            data = json.load(f)
        items = data.get("items") if isinstance(data, dict) else None
        item_count = len(items) if isinstance(items, list) else 0

        if ok:
            print(f"OK   {fp.name} (items={item_count})")
        else:
            print(f"FAIL {fp.name} (items={item_count})")
            for e in errors:
                print(f"  - {e}")
            rc = 1
    return rc


if __name__ == "__main__":
    sys.exit(main())
