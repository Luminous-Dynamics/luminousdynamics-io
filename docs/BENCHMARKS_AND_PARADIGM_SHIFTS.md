# Luminous Dynamics — benchmark strategy and paradigm shifts

**Status:** research and engineering strategy; targets below are proposed, not achieved results.
**Reviewed:** 2026-12-20

## Executive position

Luminous Dynamics should compete on verifiable outcomes rather than feature count, repository size, test count, or demo quality. The strongest shared idea across the portfolio is proof-carrying engineering: a result is bound to the exact source revision, input bytes, model or policy identity, environment, independent verifier, applicable scope, and an immutable receipt.

The product of a system is not merely its output. It is:

```text
inputs + provenance + explicit assumptions + execution
+ independent observation/verification + limitations + reproducible receipt
```

Do not call this a SOTA result until a matched, current, independently checked comparison supports the specific claim.

## Paradigm shifts

### 1. From output to qualified outcome

Measure time-to-qualified-outcome, not just inference, policy-decision or solver time. Break the path into intake, validation, normalization, model/plan construction, execution, independent verification, reconciliation and evidence publication. Report every component and the end-to-end total.

### 2. From trust scores to scoped authority and provenance

Represent who may do what, to which resource, for which purpose, under what constraints, until when, with which revocation and appeal paths. Preserve unknown and disputed states. Do not treat consensus, an embedding similarity or a reputation score as truth.

### 3. From benchmark averages to adversarial distributions

Freeze positive and negative controls. Add malformed, stale, ambiguous, out-of-distribution, replayed, downgraded, partitioned and conflict cases. Publish per-case outcomes and tails. A single aggregate must never hide a critical false accept.

### 4. From static digital twins to uncertainty-aware decision systems

Separate observed facts, inferred features, planned assets, model assumptions and synthetic scenarios. Record source and valid time separately. Quantify uncertainty and show how recommendations change when priors, sensor likelihoods, costs or stakeholder utilities change.

### 5. From autonomous mutation to bounded operations

Agents and cognitive systems can observe, propose and explain. Protected effects require independent authority checks at the effect owner, bounded scope, idempotency, observation and recovery. An unknown outcome blocks blind retry.

### 6. From isolated demos to representative-system tests

Benchmark system seams: network partitions during revocation, rollback during a partial deployment, a crowd simulation during save/reconnect, a stale sensor during an optimization, and an authorization change while an effect is in flight.

## Common benchmark contract

Every benchmark campaign should publish:

1. **Question and claim:** falsifiable question, scope, explicit non-claims and failure conditions.
2. **Frozen corpus:** versioned task list, inclusion/exclusion rules, expected outcomes, data rights, provenance and cryptographic digests.
3. **Exact build:** full commit SHA, dependencies/lockfiles, model or solver version, configuration, OS, compiler/runtime, hardware and feature flags.
4. **Matched baselines:** simple baseline, established open baseline and strongest practical baseline, with the same inputs, task semantics, resource/effort budget and stopping rules.
5. **Predeclared metrics:** accuracy/utility, false positives and negatives, latency percentiles, throughput, memory, compute/energy cost, uncertainty and failure categories.
6. **Independent check:** separate verifier, independent implementation or reviewer for critical correctness claims. Distinguish a second function in the same codebase from a genuinely independent control domain.
7. **Raw receipts:** stdout/stderr, machine-readable result, seeds, run IDs, verifier output, artifact digests, exclusions and exact commands.
8. **Reproduction:** an unaffiliated person can recreate the result from the pinned artifact. If not, label the gap.

Statuses `PASS`, `FAIL`, `BLOCKED`, `SKIPPED`, `CANCELLED`, `NOT RUN` and `INVALID` must remain distinct. Skipped work never passes by omission.

Use repeated runs and confidence intervals where randomness exists. For a zero-event safety target, publish the trial count and an appropriate confidence bound; zero observed violations is not proof of zero risk. Independence assumptions must be justified, not inferred from unique IDs alone.

## Initial numerical acceptance gates

The following are proposed Luminous Dynamics project acceptance targets, not standards or results already achieved:

- **Authority/safety:** at least 3,000 distinct hard-negative scenarios and 300 independently labelled positive controls; zero critical false permits and no more than 1% false rejection on positives. Publish exact case lineage. If cases are correlated or synthetic, do not treat them as independent statistical trials. With zero events in 3,000 independent representative trials, the one-sided 95% binomial upper bound is approximately 0.1%; this bound is invalid when independence or representativeness assumptions do not hold.
- **Performance superiority:** require at least 10% improvement on a preregistered primary metric against the strongest feasible matched baseline, with a 95% paired confidence interval excluding zero. No correctness, safety, reliability or cost regression may exceed its predeclared limit.
- **Reproducibility:** use power analysis and at least 10 independent seeds as a floor for stochastic experiments, not as automatic evidence of sufficient power. For runtime comparisons, target at least 30 paired runs for median estimates, 200 for p95 and 1,000 for p99 where tail claims matter. Publish bootstrap intervals and every run; repetition count is not a substitute for independent task cases.
- **Correctness:** 100% pass on the admitted supported known-answer suite and zero false verifier passes on the frozen mutation corpus. Unsupported problem classes remain out of scope rather than silently passing.

A campaign may choose stricter thresholds before execution. Threshold changes after seeing results require a new protocol version and separate reporting.

## Portfolio comparison and proposed targets

### Symthaea — cognitive architecture and privacy-preserving proof research

**Industry comparator families:** strong LLM/agent baselines on matched task suites; conventional vector, matrix and neural representations; task-specific cognitive baselines; and comparable proof systems.

**Distinctive hypothesis:** representation, dynamics, causal intervention and evidence about capability can be evaluated as separate mechanisms rather than collapsed into a single intelligence or consciousness number.

**Benchmark programme:** held-out task success, calibration, abstention, out-of-distribution behavior, cost and latency; HDC retrieval/binding under noise and dimension changes; ablations of CfC/LTC and other mechanisms; proof size/prover/verifier time and adversarial proof rejection.

**Targets:** statistically supported improvement over the strongest matched baseline on a preregistered task dimension; zero benchmark leakage in the adjudicated clean set; exact reproduction of the cryptographic comparison; independent construct-validity review for any consciousness-related interpretation.

**Current caveat:** Symthaea's benchmark guide says historical external registry paths are absent on its current main branch and calls its ethics suite placeholder work. It also warns against treating flawed benchmark releases or historical scores as unquestioned ground truth. These are reasons to rebuild the registry before claiming general benchmark performance.

### Mycelix — decentralized coordination and authority

**Industry comparator families:** OPA, Cedar and OpenFGA for authorization; identity/credential systems; conventional workflows/governance; and FedAvg plus robust aggregation methods for federated learning.

**Distinctive hypothesis:** scoped authority, provenance, revocation, dispute and appeal survive across agent-centric systems without pretending consensus is truth.

**Benchmark programme:** false permits/denies, indeterminate correctness, revoked/stale grants, replay, delegation widening, multi-agent partition/restart, DHT validation, challenge continuity, federated-learning attack success, model utility and communication overhead.

**Targets:** zero critical false permits and zero mutation during unknown outcomes in the admitted hard-negative corpus; preserve all disputes/revocations in export/import/replay; keep false rejection on positive controls visible and bounded.

**Current caveat:** Mycelix's own README labels the project pre-alpha and says substantially fewer clusters have real multi-agent integration tests than unit tests. Unit-test counts must not be presented as distributed correctness or production readiness.

### Symtropy — N-dimensional geometry and physics

**Industry comparator families:** Rapier, Box2D, Bullet, Jolt and PhysX where problem classes and supported features match; analytical/known-answer fixtures for mathematical correctness.

**Distinctive hypothesis:** dimension-generic geometry, extensible state coupling and deterministic replay can support research problems without embedding application-specific metrics in the classical physics core.

**Benchmark programme:** broadphase/narrowphase correctness, collision penetration, CCD miss rate, constraint residual, energy/momentum drift, determinism and replay, simulation tick p50/p95/p99, memory, scaling, long-session and combined-world behavior.

**Targets:** 100% correctness on the admitted known-answer fixtures; no hidden tolerance changes; bounded drift and no missed admitted collision cases; matched performance wins only after correctness-qualified scenes pass.

**Current caveat:** the architecture describes deterministic replay for single-threaded operation but explicitly does not guarantee cross-platform bitwise equality. Report these separately.

### Sol Atlas — spatial evidence and energy decisions

**Industry comparator families:** MATPOWER, PGLib-OPF, PowerModels.jl, HiGHS, Ipopt and optional commercial optimizers; OGC API Features, JSON-FG and STAC for geospatial interchange; robust decision and distributionally robust optimization methods.

**Distinctive hypothesis:** an energy or spatial recommendation should carry its source bytes, formulation, uncertainty, assumptions, verifier and applicability boundary. Measure time-to-qualified-solution, not just objective-return time.

**Benchmark programme:** MATPOWER-compatible formulation fidelity; DC power flow; convex DC-OPF; AC-OPF; security-constrained/chronological and distribution tracks; independent primal/dual or exact witnesses where suitable; CRS/axis/vertical/time semantics; freshness invalidation; scenario sensitivity and robust decision frontiers.

**Targets:** zero silent model-semantic loss; zero false verifier passes on mutation controls; 100% pass on supported matched-formulation known-answer cases; separate scoreboards for DC-OPF, AC-OPF, distribution, dynamic and field validation.

**Current caveat:** the Sol Atlas robust-decision report is explicitly synthetic; the OPF report dated 2026-11-17 is a benchmark contract, not a SOTA performance claim. Its comparator versions are a dated snapshot and must be refreshed before a new campaign.

### Xenia — consent-bound remote sessions

**Industry comparator families:** RustDesk, MeshCentral and Apache Guacamole for user task and media behavior; OPA, Cedar and OpenFGA for matched authorization decision semantics.

**Distinctive hypothesis:** remote access should be evaluated as a protected-effect lifecycle, not just screen streaming. Authority must be bound to the exact action/session and checked at the effect owner; outcomes must be observable and reconcilable.

**Benchmark programme:** full effect-route inventory; positive/negative authorization cases; revocation and partition races; unknown-outcome retry; consent ledger integrity; transport conformance; capture-to-display latency; frame age, quality, bitrate and input acknowledgement; cryptographic vector independence and fuzzing.

**Targets:** zero unauthorized protected effects or retries during unresolved outcomes; every route inventoried; complete revocation and ledger evidence; matched media performance with identical resolution, codec and network conditions.

**Current caveat:** Xenia's README states that it is pre-alpha and not usable as a product yet. Its M1 authorization benchmark is a preregistration proposal with no comparative measurements. Pre-production gates still require independent cryptographic review, vectors and fuzzing.

### Luminous Platform — reproducible and bounded operations

**Industry comparator families:** NixOS generations/rollback, Ansible, Salt, FleetDM and operations-agent evaluation harnesses, with matched operator tasks and effect boundaries.

**Distinctive hypothesis:** systems can automate diagnosis and planning without ambient authority to mutate the host; the host retains a safe boot and recovery path even when management services fail.

**Benchmark programme:** exact scope/revocation checks at effect time; partial-application and rollback; generation recovery; stale receipt and idempotency; participant-owned effect ledger; independent service observer; fault recovery under workload; reproducible build and supply-chain provenance.

**Targets:** zero unauthorized host mutations; zero retry while prior outcome is unknown; every injected fault remains in the denominator; recovery verified by an independent postcondition; no synthetic fixture represented as a production agent evaluation.

**Current caveat:** Continuous OpsBench is an offline deterministic evaluator, not a production agent benchmark. The qualification-core README says its candidate corpus is not frozen and that process separation and a true runner remain future work.

## Website quality benchmark

These are public website engineering targets, separate from the research portfolio benchmarks.

| Dimension | Proposed target | Verification |
|---|---|---|
| Accessibility | WCAG 2.2 AA goal | Automated axe checks plus keyboard and screen-reader review; automated checks alone do not establish conformance |
| Core Web Vitals | LCP <= 2.5 s, INP <= 200 ms, CLS <= 0.1 at p75 | Field measurements segmented by mobile and desktop; lab runs are diagnostics, not substitutes |
| First-party JavaScript | 0 executable application JS for the organizational pages | Inspect generated HTML and deployed responses; CSP disallows script execution |
| Route integrity | 100% declared routes generated and internally linked | Static-route manifest and HTML parser in CI |
| Page weight | Keep individual HTML <= 80 KiB and CSS <= 48 KiB before compression | CI byte budgets; review budget changes explicitly |
| Metadata | Unique title, description, canonical and Open Graph URL per page | Generated HTML validator and sitemap validation |
| Security headers | No third-party scripts; restrictive CSP; nosniff; frame denial; strict referrer policy | Deployed-header test on every route after actual Pages deployment |
| Availability | Establish a 99.9% monthly static-origin SLO after production telemetry exists | External uptime checks and incident log; not a pre-deployment claim |

### Website comparison

Most modern content sites gain capability through client-side frameworks, third-party scripts, analytics, widgets and external asset CDNs. Luminous Dynamics can take a different path for its organizational front door: static HTML rendered from Leptos, no database or runtime API for reading pages, no executable application JavaScript, and a small first-party stylesheet. This can reduce dependency and attack surface, but it does not automatically guarantee speed, accessibility, SEO or security. Those still require measurement and human review.

Google's current Search Central documentation recommends relevant Organization structured data and clear canonical/sitemap signals. Structured data should only be added when the organization facts and logo are verified; do not invent legal identifiers, staff counts, addresses or nonprofit status. Canonical tags and sitemap entries must agree.

## Current external references

- [WCAG 2.2 Recommendation](https://www.w3.org/TR/WCAG22/)
- [Core Web Vitals](https://web.dev/articles/vitals)
- [Google Search Central: Organization structured data](https://developers.google.com/search/docs/appearance/structured-data/organization)
- [Google Search Central: sitemap best practices](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap)
- [Lighthouse CI](https://github.com/GoogleChrome/lighthouse-ci) — useful for automated regression tracking; do not infer accessibility conformance from a single score.
- [Cloudflare Pages serving and caching](https://developers.cloudflare.com/pages/configuration/serving-pages/) and [custom response headers](https://developers.cloudflare.com/pages/configuration/headers/)

Project-specific source records and version snapshots are linked from the project's deep-dive page. Recheck upstream releases before every industry comparison; this document is a strategy, not a live leaderboard.

## Execution roadmap

### Now — static foundations

- Maintain Leptos-only first-party pages and explicit product-runtime boundaries.
- Generate all deep-dive routes from a typed registry; test route completeness, metadata, source links and sitemap parity.
- Enforce small HTML/CSS budgets and no executable first-party scripts.
- Keep benchmark record template and exact source revisions close to public claims.

### Next — executable comparator harnesses

- Symthaea: restore benchmark registry, clean split governance and matched model/agent harness.
- Mycelix: canonical multi-agent corpus, authority lifecycle and forced-attack FL matrix.
- Symtropy: shared known-answer physics scenes, baseline adapters and representative-world stress pack.
- Sol Atlas: executable pinned OPF cases, independent solution witnesses and data freshness panel.
- Xenia: route inventory, authorization/effect assurance runner and independent security review.
- Platform: process-separated OpsBench runner, frozen corpus and host recovery fault injection.

### Then — independent replication and publication

- Publish immutable result artifacts and verifier implementations.
- Invite external domain experts to preregister and run the same tasks.
- Report disagreements and negative outcomes with the same prominence as successes.
- Only use “state of the art”, “better than”, “production-ready”, “secure” or “validated” when the result scope and evidence justify that precise wording.

## Final rule

Ambition sets the research agenda. Evidence sets the public claim. A system is better only when it performs better on a clearly defined task without hiding the cost, risk, failure modes or limitations.