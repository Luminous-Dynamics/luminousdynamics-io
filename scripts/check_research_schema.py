#!/usr/bin/env python3
"""Structural checks for the published research artifact JSON Schema."""

from __future__ import annotations

import json
from pathlib import Path
import re
import sys


SCHEMA_PATH = Path(__file__).resolve().parents[1] / "docs/schemas/research-artifact.schema.json"


def main() -> int:
    try:
        schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        print(f"FAIL: cannot load research artifact schema: {error}")
        return 1

    failures: list[str] = []
    if schema.get("$schema") != "https://json-schema.org/draft/2020-12/schema":
        failures.append("schema must declare JSON Schema Draft 2020-12")
    if schema.get("type") != "object":
        failures.append("top-level schema must describe an object")
    if schema.get("additionalProperties") is not False:
        failures.append("top-level schema must reject undeclared properties")

    required = set(schema.get("required", []))
    expected = {
        "schemaVersion", "artifactId", "title", "recordedAt",
        "evidenceMaturity", "claim", "source", "method", "runs",
        "results", "controls", "limitations", "reproduction",
    }
    missing = sorted(expected - required)
    if missing:
        failures.append(f"missing required top-level fields: {', '.join(missing)}")

    definitions = schema.get("$defs", {})
    if not isinstance(definitions, dict):
        failures.append("$defs must be an object")
        definitions = {}

    local_refs: list[str] = []

    def inspect(value: object, path: str = "$") -> None:
        if isinstance(value, dict):
            ref = value.get("$ref")
            if isinstance(ref, str) and ref.startswith("#/$defs/"):
                local_refs.append(ref.rsplit("/", 1)[-1])
            elif isinstance(ref, str) and not ref.startswith("#"):
                failures.append(f"{path}: external references are not allowed")
            for key, child in value.items():
                inspect(child, f"{path}/{key}")
        elif isinstance(value, list):
            for index, child in enumerate(value):
                inspect(child, f"{path}[{index}]")

    inspect(schema)
    for name in sorted(set(local_refs) - definitions.keys()):
        failures.append(f"unresolved local schema reference: #/$defs/{name}")

    enums = schema.get("properties", {}).get("evidenceMaturity", {}).get("enum", [])
    required_maturity = {
        "proposed", "implemented", "tested_internally",
        "reproduced_internally", "independently_reproduced",
        "externally_reviewed", "deployed_and_used",
    }
    if set(enums) != required_maturity:
        failures.append("evidenceMaturity enum does not match the documented maturity vocabulary")

    result_statuses = set(
        schema.get("$defs", {}).get("result", {}).get("properties", {}).get("status", {}).get("enum", [])
    )
    required_result_statuses = {
        "pass", "fail", "blocked", "skipped", "cancelled",
        "not_run", "invalid", "inconclusive",
    }
    if result_statuses != required_result_statuses:
        failures.append("result status enum must preserve pass/fail/blocked/skipped/cancelled/not_run/invalid/inconclusive")

    revision_pattern = schema.get("$defs", {}).get("run", {}).get("properties", {}).get("sourceRevision", {}).get("pattern")
    if revision_pattern != "^[0-9a-f]{40}$":
        failures.append("run source revisions must be pinned to full lowercase 40-character Git SHAs")

    threshold_fields = set(schema.get("$defs", {}).get("threshold", {}).get("required", []))
    if "fixedBeforeRun" not in threshold_fields:
        failures.append("every benchmark threshold must explicitly declare that it was fixed before execution")
    fixed_before_run = schema.get("$defs", {}).get("threshold", {}).get("properties", {}).get("fixedBeforeRun", {})
    if fixed_before_run.get("const") is not True:
        failures.append("fixedBeforeRun must be constrained to true for a published benchmark threshold")

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}")
        return 1

    print(
        "PASS: research artifact schema structure, local references, "
        f"{len(definitions)} definitions and evidence status vocabulary validated"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
