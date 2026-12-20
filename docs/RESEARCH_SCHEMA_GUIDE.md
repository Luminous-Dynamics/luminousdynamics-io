# Research artifact schema guide

**Schema version:** 1.0.0  
**Schema dialect:** JSON Schema Draft 2020-12  
**Status:** documentation and tooling contract; not a certification service.

## What the schema is for

Use `docs/schemas/research-artifact.schema.json` to publish a machine-readable record for one bounded benchmark, experiment, engineering evaluation or technical claim.

The record binds:

- the claim, scope, non-claims and falsification conditions;
- the exact 40-character source commit and source repository;
- environment, input identity, rights, integrity digests and commands;
- baselines and thresholds fixed before execution;
- run IDs, exact source revisions, times, exit status and raw-output references;
- metric values, uncertainty and explicit outcomes;
- positive, negative, adversarial and failure-injection controls;
- reviewer identity, independence, scope and revision;
- limitations, reproduction status and correction history.

The schema rejects undeclared fields at the top level and in nested records. Update the schema version deliberately when changing its contract.

## Important semantics

### A valid JSON record is not a valid result

Schema validation checks structure and types. It does not establish that a measurement is true, a dataset is representative, a baseline is fair, or an artifact was actually executed.

The record must link to source, inputs, outputs and verifiers that another reviewer can inspect.

### Thresholds must precede execution

Every threshold requires `fixedBeforeRun: true`. If a threshold changes after results are observed, create a new protocol revision and report the old and new evaluation separately. Do not retroactively redefine success.

### Outcomes must not collapse

The result vocabulary preserves:

- `pass` and `fail`;
- `blocked`, `skipped`, `cancelled` and `not_run`;
- `invalid` and `inconclusive`.

A blocked or skipped test is not a pass. A missing or unavailable verifier cannot be treated as a successful check.

### Independence is explicit

The review record distinguishes `internal`, `external`, `unaffiliated` and `unknown`. A second component in the same process or a second function in the same repository is not automatically an independent verifier.

### Source and input identity are immutable

Use full source commit SHAs, versioned dataset references, and SHA-256 digests for inputs, lockfiles, configurations and raw outputs where possible. A branch name, moving tag or mutable download URL is not sufficient identity.

## Validation

The repository CI command:

```sh
python3 scripts/check_research_schema.py
```

checks that the schema itself is valid JSON, declares Draft 2020-12, contains the required top-level fields, resolves its local definitions, and preserves the required evidence and outcome vocabularies. It does **not** validate a separate record instance.

To validate an individual record, use a Draft 2020-12 JSON Schema validator. For example, with `check-jsonschema` installed:

```sh
check-jsonschema \
  --schemafile docs/schemas/research-artifact.schema.json \
  path/to/research-artifact.json
```

Pin the validator version in the environment used for a formal research campaign and preserve the validator's exit status and output with the run receipt.

## Suggested workflow

1. Copy `docs/RESEARCH_ARTIFACT_TEMPLATE.md` into the project that owns the experiment.
2. Assign a stable artifact ID and write the falsifiable claim and non-claims.
3. Pin the exact source revision, inputs and configuration before running.
4. Fix metrics, baselines, thresholds and stopping rules before execution.
5. Run the experiment and preserve all runs, outputs, failures and exclusions.
6. Validate the JSON record against this schema.
7. Ask an independent reviewer to reproduce or challenge the claim where the evidence level requires it.
8. Publish the record beside the source artifact and update it through explicit history entries.

## What this schema does not do

It does not run benchmarks, collect telemetry, verify cryptographic signatures, establish legal rights to a dataset, decide whether an experiment is scientifically sound, or grant a project a maturity level. Those responsibilities belong to the experiment owner and independent reviewers.

A schema-valid record is a well-formed evidence description—not proof that the described result is correct.
