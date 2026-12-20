# Research artifact record template

> **Template only.** Copy this file into a project and complete it for one bounded claim, benchmark, experiment or engineering evaluation. An incomplete record is not evidence of a result.
>
> Machine-readable companion: [research-artifact.schema.json](schemas/research-artifact.schema.json) (JSON Schema Draft 2020-12). See the [schema guide](RESEARCH_SCHEMA_GUIDE.md) for validation semantics; schema validation is not scientific validation.

## 1. Artifact identity

| Field | Value |
|---|---|
| Artifact ID | <stable-id> |
| Title | <short descriptive title> |
| Maintainer(s) | <people or team responsible> |
| Repository | <canonical repository URL> |
| Exact source revision | <full 40-character commit SHA> |
| Release / experiment version | <tag, version or run identifier> |
| Record created / updated | <YYYY-MM-DD> |
| Evidence maturity | PROPOSED / IMPLEMENTED / TESTED-INTERNALLY / REPRODUCED-INTERNALLY / INDEPENDENTLY-REPRODUCED / EXTERNALLY-REVIEWED / DEPLOYED-AND-USED |

Do not use a branch name, moving tag or “latest” as the only source reference. State the exact commit that was evaluated.

## 2. Question and claim boundary

- **Question:** What specific question is this artifact intended to answer?
- **Hypothesis:** What outcome was expected, and why?
- **Primary claim:** State one falsifiable claim in bounded language.
- **Intended decision or use:** What decision could this evidence inform?
- **Non-claims:** What does this artifact explicitly not establish?
- **Scope:** State the systems, conditions, populations, environments and time horizon covered.
- **Falsification conditions:** What observation would count against the hypothesis?

Keep aspirations, hypotheses, implementation facts and measured results in separate statements.

## 3. Method and provenance

### Environment

| Field | Value |
|---|---|
| Operating system / kernel | <exact version> |
| Hardware / accelerator | <model, memory, relevant settings> |
| Runtime / compiler / toolchain | <exact versions> |
| Dependency lockfile | <path and SHA-256> |
| Build configuration | <features, flags, profile> |
| Relevant environment variables | <names and non-secret values; never publish credentials> |

### Inputs

For every dataset, fixture, model, external service or physical instrument, record:

| Input | Version / source | License / authority | Integrity reference | Notes |
|---|---|---|---|---|
| <name> | <immutable revision or release> | <license or permission> | <SHA-256 or stable identifier> | <preprocessing, exclusions> |

Document data splits, filtering, normalization, synthetic-data generation and any known leakage risks. Do not publish private data or secrets.

### Experimental design

- **Configuration:** Link the complete configuration file.
- **Randomness:** Record every seed and whether all relevant components are deterministic.
- **Trials:** State sample size, repetitions, exclusions and stopping rules.
- **Baselines:** Name the baseline implementation, version, configuration and tuning budget.
- **Pre-registration:** Link the protocol and the timestamp at which metrics and thresholds were fixed. Mark this “not preregistered” when applicable.

## 4. Execution receipt

List the exact commands in execution order. Include working directory and any setup commands.

    <command 1>
    <command 2>
    <command 3>

| Run ID | Source SHA | Start / end | Exit status | Raw output / artifact | SHA-256 |
|---|---|---|---|---|---|
| <id> | <40-character SHA> | <timestamps + timezone> | <code> | <immutable link> | <digest> |

Retain stdout, stderr, machine-readable results and failure logs. A CI run against a different commit does not validate the recorded revision.

## 5. Metrics and outcomes

Set thresholds before running the experiment. Include units, aggregation method and uncertainty.

| Metric | Definition / unit | Baseline | Threshold fixed before run | Observed result | Uncertainty | Outcome |
|---|---|---:|---:|---:|---:|---|
| <metric> | <definition> | <value> | <threshold> | <value> | <CI, SD, interval or N/A> | PASS / FAIL / BLOCKED / NOT RUN / INVALID |

Explain every outcome. “Blocked,” “skipped,” “queued,” “cancelled” and “not run” are not passes. Report failed thresholds and negative results alongside successful ones.

## 6. Controls and robustness

Record which controls were run and link their raw outputs.

- [ ] Positive control: does the method detect a known-valid case?
- [ ] Negative control: does it reject or avoid detecting a known-invalid case?
- [ ] Adversarial or malformed inputs
- [ ] Boundary and degenerate cases
- [ ] Ablations or alternative explanations
- [ ] Sensitivity to seeds, parameters and data splits
- [ ] Failure injection, recovery and rollback where relevant
- [ ] Leakage, contamination and benchmark-overfitting checks

For each unchecked item, state whether it is not applicable, not implemented or not run. Explain why.

## 7. Independent review and operational evidence

| Review type | Reviewer / organization | Scope and revision | Findings | Public report |
|---|---|---|---|---|
| <review type> | <reviewer or N/A> | <exact SHA and scope> | <summary> | <link or N/A> |

Internal review is not independent review. A security review applies only to its stated scope and revision. A deployment claim requires an identified operating environment, service version, observation period and incident/rollback context.

## 8. Limitations and interpretation

- Known limitations:
- Unresolved risks:
- Conditions not tested:
- Generalization limits:
- Confounding variables:
- What would change the conclusion:

Do not infer physical-world properties from a simulation without independent measurements. Do not infer consciousness, general intelligence, safety, compliance or production readiness from a proxy metric or a passing test suite.

## 9. Reproduction instructions

A person other than the original author should be able to follow these steps from a clean environment:

1. Obtain the repository at the exact source SHA.
2. Obtain the documented inputs and verify their integrity references.
3. Provision the stated environment and dependencies.
4. Run the exact commands in the recorded order.
5. Compare outputs using the stated tolerance and analysis procedure.

Record whether reproduction was attempted, by whom, on what date, using which revision, and whether it succeeded. Do not call a result independently reproduced until an unaffiliated reviewer has actually repeated it.

## 10. Corrections and change history

| Date | Revision | Change | Reason | Effect on previous claims |
|---|---|---|---|---|
| <YYYY-MM-DD> | <commit SHA> | <what changed> | <why> | <none / narrowed / withdrawn / corrected> |

Preserve superseded reports and explain corrections. Never silently replace a failed result with a successful one or rewrite history so that a prior claim appears stronger than its evidence.

---

## Publication checklist

- [ ] Every claim maps to a specific artifact, source revision and result.
- [ ] Inputs, licenses, configurations, commands and outputs are traceable.
- [ ] Thresholds and baselines are defined; post-hoc changes are disclosed.
- [ ] Negative controls, failures and inconclusive results are visible.
- [ ] Skipped or queued checks are not counted as passing.
- [ ] Internal testing is distinguished from external review and independent reproduction.
- [ ] Simulations, proxies and demonstrations are not described as physical measurements or production validation.
- [ ] Limitations and non-claims are prominent.
- [ ] No credentials, personal data or restricted datasets are exposed.

**Publication rule:** if a reviewer cannot identify what was run, against which exact revision, with which inputs, and what failed, the claim is not ready to be presented as an established result.