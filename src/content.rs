//! Public project and deep-dive registries for the Luminous Dynamics website.
//!
//! Entries are evidence-bounded editorial summaries. Source repositories,
//! exact source revisions and linked artifacts remain authoritative.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectInfo {
    pub slug: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub status: &'static str,
    pub description: &'static str,
    pub repository: &'static str,
    pub featured: bool,
}

pub const PROJECTS: &[ProjectInfo] = &[
    ProjectInfo {
        slug: "symthaea",
        name: "Symthaea",
        category: "COGNITIVE ARCHITECTURE",
        status: "Active research",
        description: "Experimental cognitive architecture combining hyperdimensional computing, continuous-time dynamics and privacy-preserving proof research. It does not claim to prove consciousness or general intelligence.",
        repository: "https://github.com/Luminous-Dynamics/symthaea",
        featured: true,
    },
    ProjectInfo {
        slug: "mycelix",
        name: "Mycelix",
        category: "DECENTRALIZED COORDINATION",
        status: "Pre-alpha",
        description: "Agent-centric civic and commons infrastructure on Holochain. Its own README distinguishes unit-tested clusters from less extensively exercised multi-agent integrations.",
        repository: "https://github.com/Luminous-Dynamics/mycelix",
        featured: true,
    },
    ProjectInfo {
        slug: "symtropy",
        name: "Symtropy",
        category: "MATH & SIMULATION",
        status: "Active engineering",
        description: "A Rust N-dimensional geometry and physics engine with deterministic replay and an extensible state-coupling interface. Performance and numerical claims require matched independent benchmarks.",
        repository: "https://github.com/Luminous-Dynamics/symtropy",
        featured: true,
    },
    ProjectInfo {
        slug: "sol-atlas",
        name: "Sol Atlas",
        category: "ENERGY & SPATIAL SYSTEMS",
        status: "Research demonstrator",
        description: "A Leptos/WebGL spatial visualization and research programme exploring energy infrastructure, robust decisions, geospatial evidence and optimization. Synthetic scenarios are not field validation.",
        repository: "https://github.com/Luminous-Dynamics/sol-atlas-leptos",
        featured: true,
    },
    ProjectInfo {
        slug: "xenia",
        name: "Xenia",
        category: "SECURE REMOTE SESSIONS",
        status: "Pre-alpha",
        description: "A peer-to-peer remote-session stack with consent workflows, session security, transport conformance and operator controls. Its maintainers explicitly say it is not yet a usable product.",
        repository: "https://github.com/Luminous-Dynamics/xenia-peer",
        featured: true,
    },
    ProjectInfo {
        slug: "luminous-platform",
        name: "Luminous Platform",
        category: "REPRODUCIBLE INFRASTRUCTURE",
        status: "Active engineering",
        description: "A NixOS-oriented infrastructure portfolio combining reproducible system configuration, bounded host operations, recovery and operator-authorized change.",
        repository: "https://github.com/Luminous-Dynamics/luminous-platform",
        featured: true,
    },
    ProjectInfo {
        slug: "spark-engine",
        name: "Spark Engine",
        category: "PHYSICS & EXPERIMENT DESIGN",
        status: "Experimental research",
        description: "A Rust toolkit for investigating reported lattice-confinement-fusion anomalies through conventional physics, uncertainty analysis and discriminating experiment design. It is a research tool, not a power source.",
        repository: "https://github.com/Luminous-Dynamics/spark-engine",
        featured: false,
    },
    ProjectInfo {
        slug: "symthaea-muse",
        name: "Symthaea Muse",
        category: "CREATIVE SYSTEMS",
        status: "Research demonstrator",
        description: "Symbolic composition and music research focused on reproducible creative artifacts and transparent source material.",
        repository: "https://github.com/Luminous-Dynamics/symthaea",
        featured: false,
    },
    ProjectInfo {
        slug: "nix-signature-policy",
        name: "Nix Signature Policy",
        category: "SOFTWARE TRUST",
        status: "Active research",
        description: "A deterministic reference evaluator and conformance suite for composable signature authorization, policy migration and rollback resistance in Nix.",
        repository: "https://github.com/Luminous-Dynamics/nix-signature-policy",
        featured: false,
    },
    ProjectInfo {
        slug: "nixward",
        name: "Nixward",
        category: "SYSTEM MANAGEMENT",
        status: "Active engineering",
        description: "Evidence-bound NixOS management: observe, plan, validate, authorize, snapshot, apply, verify and recover. Cognitive signals are advisory, not machine-mutation authority.",
        repository: "https://github.com/Luminous-Dynamics/nixward",
        featured: false,
    },
];

pub fn featured_projects() -> impl Iterator<Item = &'static ProjectInfo> {
    PROJECTS.iter().filter(|project| project.featured)
}

pub fn project_detail_route(slug: &str) -> Option<String> {
    match slug {
        "symthaea" | "mycelix" | "symtropy" | "sol-atlas" | "xenia" | "luminous-platform" => {
            Some(format!("/projects/{slug}/"))
        }
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchmarkTrack {
    pub name: &'static str,
    pub metric: &'static str,
    pub target: &'static str,
    pub comparator: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComparatorReference {
    pub name: &'static str,
    pub url: &'static str,
    pub comparison_note: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectDetail {
    pub slug: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub maturity: &'static str,
    pub summary: &'static str,
    pub architecture: &'static str,
    pub paradigm_shift: &'static str,
    pub industry_comparison: &'static str,
    pub benchmarks: &'static [BenchmarkTrack],
    pub references: &'static [ComparatorReference],
    pub limitations: &'static str,
    pub next_frontier: &'static str,
    pub repository: &'static str,
    pub source_url: &'static str,
    pub source_label: &'static str,
    pub source_revision: &'static str,
    pub snapshot_date: &'static str,
}

const SYMTHAEA_BENCHMARKS: &[BenchmarkTrack] = &[
    BenchmarkTrack {
        name: "Capability and reasoning",
        metric: "Held-out task success, calibration and cost",
        target: "Compare against strong model/agent baselines on frozen tasks with identical tools, time, context and compute budgets. Publish accuracy, abstention, calibration, cost and failure type separately; require a statistically supported win on a preregistered dimension.",
        comparator: "SWE-bench Pro V2, SWE-rebench V2, Terminal-Bench 4.1.0 (pinned Harbor release), task-specific cognitive and reasoning baselines.",
    },
    BenchmarkTrack {
        name: "Representation and dynamics",
        metric: "HDC retrieval, binding, memory, latency and stability",
        target: "Publish exact operation-level and end-to-end measurements across dimensions, noise, concurrency and memory pressure. Compare against conventional vector, matrix and neural baselines with matched semantics.",
        comparator: "Exact/simple HDC baselines, SIMD implementations, standard neural and embedding representations.",
    },
    BenchmarkTrack {
        name: "Construct validity",
        metric: "Predictive validity, intervention sensitivity and false interpretation",
        target: "Preregister construct-to-measure links, negative controls and ablations. No consciousness inference from a proxy or correlated scalar; independent reviewers must be able to reproduce the analysis.",
        comparator: "Task-specific validated psychometric/neuroscience measures and alternative explanatory models.",
    },
    BenchmarkTrack {
        name: "Privacy-preserving proofs",
        metric: "Proof size, prover/verifier time, memory and soundness tests",
        target: "Reproduce the exact circuit and baseline with public fixtures; compare equivalent statements and security assumptions. Require independent verification and adversarial malformed-proof rejection.",
        comparator: "Pinned prime-field and binary-field proof systems, matched circuit semantics and security levels.",
    },
];

const MYCELIX_BENCHMARKS: &[BenchmarkTrack] = &[
    BenchmarkTrack {
        name: "Authority correctness",
        metric: "False permit, false deny and indeterminate rates",
        target: "Zero critical false permits on a frozen hard-negative corpus covering wrong scope, expired/revoked authority, stale epochs, replay, delegation widening and unknown context. Track false rejection on positive controls separately.",
        comparator: "OPA, Cedar and OpenFGA with equivalent policy, relationship and context semantics; unsupported dimensions remain explicitly unsupported.",
    },
    BenchmarkTrack {
        name: "Multi-agent correctness",
        metric: "Cross-agent consistency, DHT validation and recovery",
        target: "Build a repeatable multi-agent matrix with partitions, concurrent updates, late joins, restart, clock skew and DHT disagreement. No silent conflict loss; every unresolved result remains visible and replayable.",
        comparator: "Holochain-native validation baselines and centralized service equivalents with equivalent identity and consistency guarantees.",
    },
    BenchmarkTrack {
        name: "Lifecycle and governance",
        metric: "Revocation visibility, appeal continuity and evidence provenance",
        target: "100% preservation of challenge, appeal, revocation and provenance records through export/import/replay fixtures; zero mutation while an outcome is unknown.",
        comparator: "Conventional identity, authorization, workflow and governance stacks, evaluated per capability rather than one composite score.",
    },
    BenchmarkTrack {
        name: "Federated learning",
        metric: "Model utility, attack success, false rejection and communication cost",
        target: "Force deterministic Byzantine attacks and non-IID shifts; include honest-only, no-defense and defense controls. Report per-round convergence and confidence intervals; no attack-free run counts as attack resistance.",
        comparator: "FedAvg, robust aggregation baselines (Krum/Multi-Krum/median/trimmed mean) and matched centralized references.",
    },
];

const SYMTROPY_BENCHMARKS: &[BenchmarkTrack] = &[
    BenchmarkTrack {
        name: "Numerical correctness",
        metric: "Collision, contact, constraint and conservation error",
        target: "Use a frozen known-answer suite across dimensions and conditioning. Publish contact penetration, constraint residuals, energy/momentum drift and all unsupported cases. No hidden tolerance relaxation.",
        comparator: "Reference analytical cases and matched scenes in Rapier, Box2D, Bullet, Jolt or PhysX where the same problem class is supported.",
    },
    BenchmarkTrack {
        name: "Performance",
        metric: "Simulation steps/s, p50/p95/p99 tick time, memory and CPU",
        target: "Measure cold/warm start, body count, shape mix, contact density, joints, sleeping and CCD separately. Publish machine profile, exact build, variance and performance per correctness-qualified scene.",
        comparator: "Rapier, Box2D, Bullet, Jolt and PhysX on equivalent hardware, solver iteration and determinism settings.",
    },
    BenchmarkTrack {
        name: "Replay and determinism",
        metric: "Replay divergence and cross-run state hashes",
        target: "Require exact same-build replay for admitted deterministic modes. Report cross-platform floating-point differences separately; do not imply bitwise cross-platform determinism without proof.",
        comparator: "Engine replay/rollback facilities with identical input streams and authority models.",
    },
    BenchmarkTrack {
        name: "Representative world stress",
        metric: "Combined-scene performance and invariant preservation",
        target: "Run the published seven-scene matrix, long sessions, network loss, resource pressure and recovery. Critical state loss, duplicated authority, persistent identity loss or dropped accessibility signals fail the gate.",
        comparator: "Representative combined scenes, not isolated microbenchmarks or asset-only demos.",
    },
];

const SOL_ATLAS_BENCHMARKS: &[BenchmarkTrack] = &[
    BenchmarkTrack {
        name: "Grid optimization",
        metric: "Formulation identity, feasible residuals and time-to-qualified-solution",
        target: "Compare MATPOWER-compatible DCMP formulations on pinned cases; report source/model digests, model-build time, solve time, independent witness time, residuals, KKT/gap and memory. Keep DC and AC formulations on separate scoreboards.",
        comparator: "MATPOWER 8.1, PGLib-OPF v23.07, PowerModels.jl DCMP, HiGHS 1.15.1, Ipopt 3.14.4 and optional Gurobi 14.0 as recorded in the 17 Nov 2026 research snapshot.",
    },
    BenchmarkTrack {
        name: "Decision robustness",
        metric: "Regret and decision stability under prior/likelihood ambiguity",
        target: "Publish nominal EVSI, maximin, minimax regret and finite-support TV-DRO frontiers. Add data-driven ambiguity sets only when calibration samples and confidence assumptions exist.",
        comparator: "Decision-theoretic baselines and robust optimization formulations; synthetic fixtures must remain labelled synthetic.",
    },
    BenchmarkTrack {
        name: "Geospatial fidelity",
        metric: "CRS, axis-order, vertical datum, time and provenance preservation",
        target: "Zero silent coordinate reinterpretations; report geometry-class-specific error and explicit loss for unsupported fields. Distinguish mapped data from planned, inferred or simulated infrastructure.",
        comparator: "OGC API Features, JSON-FG, STAC and domain-specific public datasets with version-pinned adapters.",
    },
    BenchmarkTrack {
        name: "Evidence freshness",
        metric: "Stale-source detection and decision invalidation",
        target: "Force stale sensor, missing provenance, changed scenario, changed model convention and unverified authority. A stale or unknown critical input must invalidate the decision receipt or hold the decision.",
        comparator: "Conventional GIS, energy planning and digital-twin pipelines with explicit source freshness and uncertainty metadata.",
    },
];

const XENIA_BENCHMARKS: &[BenchmarkTrack] = &[
    BenchmarkTrack {
        name: "Authorization decision",
        metric: "Decision correctness and p50/p95/p99 latency",
        target: "Evaluate allow/deny/indeterminate on identical frozen subject/action/resource/context cases. Report false permits, false denies, cache behavior, startup and revocation visibility separately.",
        comparator: "OPA, Cedar and OpenFGA under equivalent semantics; unsupported scope dimensions must not silently become allows.",
    },
    BenchmarkTrack {
        name: "Remote-effect assurance",
        metric: "Unauthorized effects, route coverage and outcome reconciliation",
        target: "Enumerate every effect-capable route. Zero unauthorized protected effects, retries during unknown outcomes or false success claims across the full route matrix.",
        comparator: "Remote-session products are task-completion comparators; they are not assumed to provide equivalent consent-ledger or proof-of-effect semantics.",
    },
    BenchmarkTrack {
        name: "Transport and media",
        metric: "Frame quality, end-to-end latency, bandwidth and recovery",
        target: "Matched LAN/WAN/loss/jitter workloads across TCP, WebSocket and QUIC; report p50/p95/p99, bitrate, frame age, input acknowledgement and bounded queue behavior.",
        comparator: "RustDesk, MeshCentral and Apache Guacamole on equivalent capture/codec/resolution/network profiles.",
    },
    BenchmarkTrack {
        name: "Cryptographic assurance",
        metric: "Independent vectors, replay resistance, fuzz findings and key lifecycle",
        target: "Independent protocol/vector implementation, fuzzing, rekey and downgrade tests, consent-binding tests, ledger verification and a scoped external security review before any production claim.",
        comparator: "Established protocol/security designs and independent cryptographic review, not feature-count comparison.",
    },
];

const PLATFORM_BENCHMARKS: &[BenchmarkTrack] = &[
    BenchmarkTrack {
        name: "Host mutation authority",
        metric: "Unauthorized dispatch, scope drift and unknown-outcome retry",
        target: "Zero unauthorized host mutations. Revalidate exact scope at effect time; no retry until an unknown prior effect is reconciled. Cognitive/agent recommendations remain advisory.",
        comparator: "NixOS native generation/rollback, Ansible, Salt and endpoint-management workflows under matched operator tasks.",
    },
    BenchmarkTrack {
        name: "Recovery",
        metric: "Rollback success, recovery time and persistent-state integrity",
        target: "Inject failed builds, partial activation, interrupted updates and stale receipts. Preserve the last known-good boot path and verify rollback by independent postcondition, not command exit alone.",
        comparator: "NixOS generations and established configuration-management rollback/recovery approaches.",
    },
    BenchmarkTrack {
        name: "Operations agent evaluation",
        metric: "Task outcome, intervention quality and service recovery",
        target: "Keep agent decisions, participant-owned effect receipts and independent service observations on separate evidence planes. Score every injected fault, including faults that clear before invocation; never use a synthetic fixture as a production benchmark.",
        comparator: "Continuous-operations evaluators and no-action twins under identical workloads, fault schedule and workload identity.",
    },
    BenchmarkTrack {
        name: "Supply-chain and reproducibility",
        metric: "Build reproducibility, policy integrity and rollback resistance",
        target: "Pin flake inputs, toolchains and manifests; verify signed artifact/provenance chains; test downgrade, key rotation and recovery. Publish exactly which hosts and profiles were qualified.",
        comparator: "NixOS build reproducibility, SLSA-style provenance and established software supply-chain verification practices.",
    },
];

const SYMTHAEA_REFERENCES: &[ComparatorReference] = &[
    ComparatorReference {
        name: "SWE-bench Pro V2",
        url: "https://labs.scale.com/leaderboard/swe_bench_pro_public_v2",
        comparison_note: "Long-horizon repository engineering tasks. The 22 September 2026 public V2 split has 642 tasks across 11 repositories and a network-locked protocol. Pin the task/verifier revision and agent budget; retain task-level grades and cost.",
    },
    ComparatorReference {
        name: "SWE-rebench V2",
        url: "https://huggingface.co/collections/nebius/swe-rebench-v2",
        comparison_note: "Fresh issue-derived multilingual engineering tasks. Keep training-oriented V2.1 RL material out of held-out evaluation, pin dataset revisions, and check repository/task overlap before scoring.",
    },
    ComparatorReference {
        name: "Terminal-Bench 4.1",
        url: "https://www.tbench.ai/?version=4.1",
        comparison_note: "Current release as of 9 November 2026. Pin Harbor task release v4.1.0 and its verifier; 4.1 updates verifiers for reward-hack resistance and correctness. Do not pool scores across major versions.",
    },
    ComparatorReference {
        name: "Symthaea benchmark guide",
        url: "https://github.com/Luminous-Dynamics/symthaea/blob/a50a1dea807b0c7ddef0b6f631af68567b773aea/benches/BENCHMARK_GUIDE.md",
        comparison_note: "Current benchmark registry status and explicit caveats. The guide says prior external registry paths are absent on that main revision.",
    },
];

const MYCELIX_REFERENCES: &[ComparatorReference] = &[
    ComparatorReference {
        name: "Open Policy Agent",
        url: "https://www.openpolicyagent.org/docs",
        comparison_note: "General-purpose policy engine. Compare matched policy semantics and measure decision evaluation separately from effect enforcement.",
    },
    ComparatorReference {
        name: "Cedar policy validation",
        url: "https://docs.cedarpolicy.com/policies/validation.html",
        comparison_note: "Schema-aware policy validation catches type, entity, action and attribute mismatches; it does not prove policy intent or remote-effect correctness.",
    },
    ComparatorReference {
        name: "OpenFGA",
        url: "https://openfga.dev/docs",
        comparison_note: "Relationship-based authorization. Pin authorization model, datastore, cache and consistency options for fair comparison.",
    },
    ComparatorReference {
        name: "OpenFGA query consistency",
        url: "https://openfga.dev/blog/query-consistency-options-announcement",
        comparison_note: "A concrete example of latency-versus-consistency trade-offs; benchmark cached and higher-consistency requests separately.",
    },
];

const SYMTROPY_REFERENCES: &[ComparatorReference] = &[
    ComparatorReference {
        name: "Rapier",
        url: "https://rapier.rs/docs/",
        comparison_note: "Rust 2D/3D real-time rigid-body and collision engine. Compare only shared dimensional and feature subsets.",
    },
    ComparatorReference {
        name: "Box2D",
        url: "https://box2d.org/documentation/index",
        comparison_note: "Mature 2D rigid-body solver and collision routines. Use as a specialized 2D reference, not as a generic N-dimensional baseline.",
    },
    ComparatorReference {
        name: "Jolt Physics",
        url: "https://github.com/jrouwe/JoltPhysics",
        comparison_note: "Multi-core-friendly rigid-body simulation and collision detection; pin a specific release/commit for reproducible results.",
    },
    ComparatorReference {
        name: "Bullet Physics",
        url: "https://github.com/bulletphysics/bullet3",
        comparison_note: "Widely used 3D collision detection and multi-physics SDK; compare matched scene semantics and solver settings.",
    },
    ComparatorReference {
        name: "NVIDIA PhysX 5",
        url: "https://nvidia-omniverse.github.io/PhysX/physx/latest/index.html",
        comparison_note: "Current PhysX 5 SDK documentation. It is a 3D reference with different threading and platform assumptions.",
    },
];

const SOL_ATLAS_REFERENCES: &[ComparatorReference] = &[
    ComparatorReference {
        name: "MATPOWER",
        url: "https://matpower.org/",
        comparison_note: "Power-system power-flow and OPF reference. Match exact formulation semantics, including DCMP conventions, taps and phase shifts.",
    },
    ComparatorReference {
        name: "PGLib-OPF",
        url: "https://github.com/power-grid-lib/pglib-opf",
        comparison_note: "Standardized AC-OPF case library. Pin release and case identity; published baseline timings are historical context, not a current leaderboard.",
    },
    ComparatorReference {
        name: "PowerModels.jl",
        url: "https://github.com/lanl-ansi/PowerModels.jl",
        comparison_note: "Common modeling framework for power flow and OPF formulations. Keep DCP, DCMP, AC and relaxation models on separate scoreboards.",
    },
    ComparatorReference {
        name: "HiGHS",
        url: "https://highs.dev/",
        comparison_note: "Open LP, MIP and QP solver. Appropriate for supported convex formulations; not an AC-OPF nonlinear modeling system.",
    },
    ComparatorReference {
        name: "Ipopt",
        url: "https://www.coin-or.org/Ipopt/",
        comparison_note: "Open nonlinear optimizer. Report local-solution status and independent feasibility/optimality checks; do not describe local NLP output as a global optimum.",
    },
    ComparatorReference {
        name: "Gurobi Optimizer",
        url: "https://docs.gurobi.com/projects/optimizer/en/current/",
        comparison_note: "Commercial LP, QP and MIP comparator. Run matched workloads locally; vendor claims are not substitutes for the project's own evidence.",
    },
];

const XENIA_REFERENCES: &[ComparatorReference] = &[
    ComparatorReference {
        name: "RustDesk",
        url: "https://rustdesk.com/docs/en/",
        comparison_note: "Working open-source remote desktop alternative. Compare connection success, media quality, user task completion and network conditions.",
    },
    ComparatorReference {
        name: "MeshCentral",
        url: "https://docs.meshcentral.com/",
        comparison_note: "Self-hosted remote computer management platform with desktop, terminal and file-management workflows.",
    },
    ComparatorReference {
        name: "Apache Guacamole",
        url: "https://guacamole.apache.org/doc/gug/",
        comparison_note: "Clientless HTML5 remote desktop gateway. Compare as a product-task baseline, not as proof of identical consent/effect security semantics.",
    },
    ComparatorReference {
        name: "Open Policy Agent",
        url: "https://www.openpolicyagent.org/docs",
        comparison_note: "Matched policy-decision baseline for subject/action/resource/context decisions.",
    },
    ComparatorReference {
        name: "Cedar policy validation",
        url: "https://docs.cedarpolicy.com/policies/validation.html",
        comparison_note: "Schema validation and policy diagnostics comparator; not remote effect-owner enforcement.",
    },
    ComparatorReference {
        name: "OpenFGA",
        url: "https://openfga.dev/docs",
        comparison_note: "Relationship authorization comparator. Pin consistency and cache semantics.",
    },
];

const PLATFORM_REFERENCES: &[ComparatorReference] = &[
    ComparatorReference {
        name: "NixOS manual",
        url: "https://nixos.org/manual/nixos/stable/",
        comparison_note: "Native declarative system configuration, generations and rollback reference for host-state and recovery tasks.",
    },
    ComparatorReference {
        name: "Ansible",
        url: "https://docs.ansible.com/projects/ansible/latest/",
        comparison_note: "Agentless configuration and automation baseline. Compare idempotency, operator effort, drift and recovery under the same task envelope.",
    },
    ComparatorReference {
        name: "Salt Project",
        url: "https://docs.saltproject.io/en/latest/",
        comparison_note: "Event-driven infrastructure and configuration management baseline for fleet operations and orchestration.",
    },
    ComparatorReference {
        name: "Continuous OpsBench",
        url: "https://github.com/Luminous-Dynamics/luminous-platform/tree/8b9f7bc2eeb1c9cea5da798b4e6994c2fac87332/research/continuous-opsbench-v0.1",
        comparison_note: "The project's deterministic offline evaluator. Its own README says it evaluates supplied records and is not a live production agent benchmark.",
    },
];

pub const PROJECT_DETAILS: &[ProjectDetail] = &[
    ProjectDetail {
        slug: "symthaea",
        name: "Symthaea",
        category: "COGNITIVE ARCHITECTURE",
        maturity: "Experimental cognitive architecture and proof research",
        summary: "An experimental cognitive architecture combining hyperdimensional representations, continuous-time dynamics, active-inference research and privacy-preserving proof systems. Its own README explicitly rejects claims that the system is conscious or generally intelligent.",
        architecture: "The research system combines hyperdimensional computing (HDC), closed-form liquid neural dynamics (CfC/LTC), cognitive and consciousness-relevant indicators, and a zero-knowledge proof stack. The useful engineering question is whether these mechanisms produce measurable, reproducible capabilities under matched tasks—not whether a large codebase or a Φ-like score proves an inner experience.",
        paradigm_shift: "Move from a single intelligence or consciousness score toward a layered evidence model: representation quality, task capability, causal intervention, calibration, robustness and privacy properties are measured independently. A result should state exactly which mechanism caused an improvement and what alternative explanations were excluded.",
        industry_comparison: "The practical competition is not only against other cognitive architectures. It includes strong transformer/LLM agents, conventional vector and neural representations, task-specific reasoning systems and mature benchmark harnesses. Symthaea's benchmark guide itself warns that historical external benchmark registry paths are absent on its current main branch. Terminal-Bench 4.0 had documented verifier issues; the benchmark subsequently released 4.1 with verifier updates for reward-hack resistance and correctness. Use the pinned 4.1.0 task/verifier release, preserve 4.0 results as a separate historical series, and independently adjudicate high-impact task outcomes. Every comparison therefore needs pinned task revisions and independent task adjudication.",
        benchmarks: SYMTHAEA_BENCHMARKS,
        references: SYMTHAEA_REFERENCES,
        limitations: "The public source reports a mix of internally reproduced cryptographic primitives, measured single-machine loop telemetry, partially supported cognitive indicators and retracted leakage-inflated moral-reasoning figures. Its benchmark guide labels the ethics suite as placeholder work and warns that external suite paths previously referenced are not currently reproducible from that checkout. None of this establishes consciousness, AGI, medical validity or general capability.",
        next_frontier: "Restore and freeze a licensed external benchmark registry; establish clean held-out task sets; compare HDC/CfC mechanisms with simple and strong neural baselines; measure calibration and out-of-distribution behavior; run blinded independent replications; and attach every result to a content-addressed artifact bundle.",
        repository: "https://github.com/Luminous-Dynamics/symthaea",
        source_url: "https://github.com/Luminous-Dynamics/symthaea/blob/a50a1dea807b0c7ddef0b6f631af68567b773aea/README.md",
        source_label: "README and evidence table",
        source_revision: "a50a1dea807b0c7ddef0b6f631af68567b773aea",
        snapshot_date: "2026-12-18",
    },
    ProjectDetail {
        slug: "mycelix",
        name: "Mycelix",
        category: "DECENTRALIZED COORDINATION",
        maturity: "Pre-alpha research project",
        summary: "A Holochain-based civic and commons infrastructure programme for identity, credentials, governance, economic coordination and domain applications. The repository's own maturity notes distinguish unit tests from real multi-agent integration and deployed application evidence.",
        architecture: "Mycelix groups agent-centric application clusters and shared SDKs around Holochain's distributed hash table and validation model. The intended value is not decentralization by itself: it is the explicit representation of authority, consent, provenance, dispute and revocation across systems that do not share one central operator.",
        paradigm_shift: "Treat trust as a set of scoped, revocable, time-bounded claims with provenance and appeal—not as one reputation number or a vote that magically turns an assertion into truth. Preserve conflicting evidence and unresolved states instead of resolving them by convenience or majority.",
        industry_comparison: "Compare narrow capabilities against centralized authorization engines such as OPA, Cedar and OpenFGA; identity/credential standards and wallet stacks; conventional workflow systems; and federated-learning baselines. Holochain's agent-centric data model changes the trust and consistency assumptions, so comparisons must match the semantics rather than simply compare request latency.",
        benchmarks: MYCELIX_BENCHMARKS,
        references: MYCELIX_REFERENCES,
        limitations: "The root README describes Mycelix as pre-alpha and says that substantially fewer clusters have real multi-agent integration coverage than unit-test coverage. Some README host references are legacy and should not be used as current service links. Repository test counts are not evidence of production safety or complete multi-agent behavior.",
        next_frontier: "Make a machine-readable maturity registry by cluster; create a canonical multi-agent test harness; freeze threat and authority corpora; measure revocation and dispute continuity under partitions and clock skew; and publish a per-cluster deployment and operator-readiness record.",
        repository: "https://github.com/Luminous-Dynamics/mycelix",
        source_url: "https://github.com/Luminous-Dynamics/mycelix/blob/a4a3b3c3a5fe207898e8299ae3810c28550fda33/README.md",
        source_label: "README and maturity matrix",
        source_revision: "a4a3b3c3a5fe207898e8299ae3810c28550fda33",
        snapshot_date: "2026-12-17",
    },
    ProjectDetail {
        slug: "symtropy",
        name: "Symtropy",
        category: "MATH & SIMULATION",
        maturity: "Active engineering with experimental research extensions",
        summary: "A Rust N-dimensional geometry and physics engine with generalized shapes, collision detection, constraints, replay and an extensible callback for state-coupled physics.",
        architecture: "The core separates dimension-generic mathematics from physics stepping and optional coupled domains. Its documented architecture includes GJK/EPA collision handling, continuous collision detection, warm-started contacts, joints, ray casting and deterministic record/replay within stated limits. A callback interface permits alternative state metrics to modulate forces, impulses and friction without hardwiring those metrics into the core.",
        paradigm_shift: "Make simulation assumptions explicit and extensible: geometry dimension, physical state and application-specific coupling should be separable. The valuable leap is not merely adding a 4D demo; it is giving researchers a reproducible way to test new couplings while preserving classical baselines, dimensional correctness and conservation/error reporting.",
        industry_comparison: "The conventional comparison set includes mature 2D/3D engines such as Box2D and Rapier, plus Bullet, Jolt and PhysX where problem classes match. These engines have years of production tuning. Symtropy's proposed differentiator is dimension-generic geometry, replay and configurable state coupling—not a present claim of superior speed or physical fidelity.",
        benchmarks: SYMTROPY_BENCHMARKS,
        references: SYMTROPY_REFERENCES,
        limitations: "The README reports 827 tests and multiple crates, but those counts do not establish numerical robustness or industry-leading throughput. The architecture describes single-thread deterministic stepping and explicitly does not guarantee bitwise cross-platform equality. State-coupled or consciousness-inspired physics must be treated as a model hypothesis, not an established physical law.",
        next_frontier: "Build a matched engine-comparison harness with common scenes and tolerances; separate generic classical physics from optional research couplings; measure energy/momentum drift and CCD correctness before speed; then publish representative combined-world stress and long-session replay receipts.",
        repository: "https://github.com/Luminous-Dynamics/symtropy",
        source_url: "https://github.com/Luminous-Dynamics/symtropy/blob/c7db32206eaab58ed2d1ae3c402323e63c343595/README.md",
        source_label: "README and crate overview",
        source_revision: "c7db32206eaab58ed2d1ae3c402323e63c343595",
        snapshot_date: "2026-12-17",
    },
    ProjectDetail {
        slug: "sol-atlas",
        name: "Sol Atlas",
        category: "ENERGY & SPATIAL SYSTEMS",
        maturity: "Research demonstrator and benchmark programme",
        summary: "A Leptos/WebGL2 spatial visualization paired with Rust data and decision research for energy infrastructure, geospatial evidence and robust optimization.",
        architecture: "The repository contains a Leptos CSR application using WebGL2, a Rust core, geospatial datasets and research contracts for energy optimization, robust decision analysis and source provenance. The strategic direction is to bind a map layer or solver recommendation to its source, timestamp, uncertainty, model assumptions and independent checks.",
        paradigm_shift: "Move beyond a persuasive digital twin toward a decision system that can explain what is known, what is inferred, what is simulated, how stale each input is, and whether a decision remains stable under plausible alternative assumptions. The optimization target becomes time-to-qualified-solution: intake, model construction, solver output, independent verification and evidence receipt.",
        industry_comparison: "The energy optimization work records a comparator snapshot dated 17 November 2026: MATPOWER 8.1, PGLib-OPF v23.07, PowerModels.jl, HiGHS 1.15.1, Ipopt 3.14.4 and optional Gurobi 14.0. It carefully separates MATPOWER-compatible DCMP from other DC approximations and distinguishes DC-OPF, AC-OPF, security-constrained, distribution and physical validation. These version references must be rechecked before each new campaign.",
        benchmarks: SOL_ATLAS_BENCHMARKS,
        references: SOL_ATLAS_REFERENCES,
        limitations: "The robust-decision report is explicitly a synthetic benchmark and research direction, not field performance. The energy optimization document is a benchmark contract and paradigm-shift plan, not a claim of state-of-the-art solver performance. Visualized sites may be planned, inferred or simulated and must not be represented as verified operating assets without source evidence.",
        next_frontier: "Turn the OPF benchmark contract into an executable, version-pinned matched panel; add independent primal/dual or exact-witness checking where appropriate; integrate temporal freshness and distributionally robust decision frontiers; and label every map feature by source, date, uncertainty and status.",
        repository: "https://github.com/Luminous-Dynamics/sol-atlas-leptos",
        source_url: "https://github.com/Luminous-Dynamics/sol-atlas-leptos/blob/39ca1e10a8edcc986e3326a77ccfd825e9d1b66d/docs/research/ENERGY_OPF_BENCHMARK_AND_PARADIGM_SHIFT_2026-11-17.md",
        source_label: "Energy optimization benchmark plan",
        source_revision: "39ca1e10a8edcc986e3326a77ccfd825e9d1b66d",
        snapshot_date: "2026-11-17",
    },
    ProjectDetail {
        slug: "xenia",
        name: "Xenia",
        category: "SECURE REMOTE SESSIONS",
        maturity: "Pre-alpha — not yet a usable product",
        summary: "A peer-to-peer remote-session stack separating its application layer from a reusable wire protocol, with consent, operator authorization, transport and session-state research.",
        architecture: "The application workspace contains host and viewer components, capture, video, input, transport, handshake, ledger and operator-control crates. The wire protocol is maintained separately. The repository describes TCP, WebSocket and Iroh QUIC transport paths, explicit session/consent state and bounded input/media behavior, with Wayland as the supported desktop security boundary.",
        paradigm_shift: "Evaluate remote access as a protected effect system, not just a working video stream. A policy decision is only the beginning: authority must bind to the exact session and action, be checked at the effect owner, be revocable, and leave a verifiable account of what actually happened. Unknown outcomes must not trigger blind retries.",
        industry_comparison: "The repository names RustDesk, MeshCentral and Apache Guacamole as working alternatives today. They are useful product-task comparators, but not assumed to have the same security semantics. For the narrower authorization decision track, compare OPA, Cedar and OpenFGA with matched policies and context.",
        benchmarks: XENIA_BENCHMARKS,
        references: XENIA_REFERENCES,
        limitations: "The repository's own prominent notice says Xenia is pre-alpha and not usable as a product yet. The M1 authorization benchmark is a preregistration proposal with no comparative measurements. The pre-production gate document requires independent cryptographic review, cross-implementation test vectors, fuzzing and complete operational auditability before a production claim.",
        next_frontier: "Finish the effect-capable route inventory; run the preregistered positive/negative policy corpus; test real effect-owner enforcement and revocation under partition/restart; verify the consent ledger independently; and commission scoped external cryptographic/security review.",
        repository: "https://github.com/Luminous-Dynamics/xenia-peer",
        source_url: "https://github.com/Luminous-Dynamics/xenia-peer/blob/e63e127d1340aed04486d18fc1ba7cc6a78e24f3/README.md",
        source_label: "README and pre-alpha notice",
        source_revision: "e63e127d1340aed04486d18fc1ba7cc6a78e24f3",
        snapshot_date: "2026-12-18",
    },
    ProjectDetail {
        slug: "luminous-platform",
        name: "Luminous Platform",
        category: "REPRODUCIBLE INFRASTRUCTURE",
        maturity: "Active engineering; qualification tools remain prototype/research",
        summary: "A NixOS-oriented infrastructure portfolio connecting reproducible system definitions, operator-authorized host operations, recovery and remote-session components.",
        architecture: "The public platform overview describes Sovereign Boot, Nixward, Luminous Edge and Xenia as separate components. Its key safety boundary is that platform components may observe host state but must never be required for host boot; Nixward is read-only by default and host actuation requires an explicit operator receipt.",
        paradigm_shift: "Treat operations automation as a controlled, observable transaction rather than an agent with ambient shell access. Separate intent, authority, dispatch, participant effect, independent observation and recovery. The host must retain a viable boot and recovery path even when the management layer fails.",
        industry_comparison: "The relevant comparison set spans NixOS generations and rollback, Ansible, Salt, FleetDM and emerging operations-agent evaluators. These tools solve overlapping but not identical problems; compare matched workflows and authority boundaries, not overall feature lists. The repository's Continuous OpsBench is explicitly an offline deterministic evaluator, not a production agent benchmark.",
        benchmarks: PLATFORM_BENCHMARKS,
        references: PLATFORM_REFERENCES,
        limitations: "The platform README lists multiple components at different maturity levels, including private/incubating work. The qualification-core prototype README explicitly says it is not yet an agent runner, production runtime gate or independent process boundary, and that its corpus is not frozen. Synthetic conformance tests must not be presented as production evidence.",
        next_frontier: "Connect deterministic offline evaluators to a process-separated runner; freeze and hash the task corpus; use participant-owned effect receipts and genuinely independent service observers; exercise recovery on disposable hosts; and make Nixward the only host transaction authority.",
        repository: "https://github.com/Luminous-Dynamics/luminous-platform",
        source_url: "https://github.com/Luminous-Dynamics/luminous-platform/blob/8b9f7bc2eeb1c9cea5da798b4e6994c2fac87332/README.md",
        source_label: "Platform architecture and safety contracts",
        source_revision: "8b9f7bc2eeb1c9cea5da798b4e6994c2fac87332",
        snapshot_date: "2026-11-28",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn project_slugs_are_unique() {
        let slugs: BTreeSet<_> = PROJECTS.iter().map(|project| project.slug).collect();
        assert_eq!(slugs.len(), PROJECTS.len(), "project slugs must be unique");
    }

    #[test]
    fn project_detail_records_are_unique_and_match_catalogue() {
        let slugs: BTreeSet<_> = PROJECT_DETAILS.iter().map(|project| project.slug).collect();
        assert_eq!(
            slugs.len(),
            PROJECT_DETAILS.len(),
            "project detail slugs must be unique"
        );

        for detail in PROJECT_DETAILS {
            assert!(
                PROJECTS.iter().any(|project| project.slug == detail.slug),
                "detail {} must have a catalogue entry",
                detail.slug
            );
            let expected = format!("/projects/{}/", detail.slug);
            assert_eq!(
                project_detail_route(detail.slug).as_deref(),
                Some(expected.as_str()),
                "detail {} must have a matching static route",
                detail.slug
            );
        }
    }

    #[test]
    fn source_revisions_are_full_git_shas() {
        for detail in PROJECT_DETAILS {
            assert_eq!(
                detail.source_revision.len(),
                40,
                "{} source revision must be a full 40-character SHA",
                detail.slug
            );
            assert!(
                detail
                    .source_revision
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()),
                "{} source revision must be lowercase hexadecimal",
                detail.slug
            );
            assert!(
                detail.source_url.contains(detail.source_revision),
                "{} source URL must bind to the recorded revision",
                detail.slug
            );
        }
    }

    #[test]
    fn every_detail_has_bounded_benchmark_tracks_and_references() {
        for detail in PROJECT_DETAILS {
            assert!(
                !detail.benchmarks.is_empty(),
                "{} must define at least one benchmark track",
                detail.slug
            );
            for track in detail.benchmarks {
                assert!(!track.name.trim().is_empty());
                assert!(!track.metric.trim().is_empty());
                assert!(!track.target.trim().is_empty());
                assert!(!track.comparator.trim().is_empty());
            }
            assert!(
                !detail.references.is_empty(),
                "{} must define official comparison references",
                detail.slug
            );
            for reference in detail.references {
                assert!(!reference.name.trim().is_empty());
                assert!(reference.url.starts_with("https://"));
                assert!(!reference.comparison_note.trim().is_empty());
            }
        }
    }

    #[test]
    fn only_published_detail_projects_have_detail_routes() {
        let routed: BTreeSet<_> = PROJECTS
            .iter()
            .filter(|project| project_detail_route(project.slug).is_some())
            .map(|project| project.slug)
            .collect();
        let detailed: BTreeSet<_> = PROJECT_DETAILS.iter().map(|project| project.slug).collect();
        assert_eq!(routed, detailed);
    }
}
