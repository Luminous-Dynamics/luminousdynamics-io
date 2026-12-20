use leptos::prelude::*;

use crate::components::{Callout, EvidenceFlow, InfoCard, PageHero, PageMeta, SiteLayout};

#[component]
pub fn BenchmarksPage() -> impl IntoView {
    view! {
        <PageMeta
            title="Benchmarks & State-of-the-Art Strategy — Luminous Dynamics"
            description="A common benchmarking contract for Luminous Dynamics: matched industry baselines, independent verification, uncertainty, failure accounting and proof-carrying results."
            canonical="https://luminousdynamics.io/benchmarks/"
        />
        <SiteLayout>
            <PageHero
                eyebrow="Competitive research and engineering"
                title="Compete on evidence, not on claims."
                description="A practical strategy for comparing our systems against established tools, identifying real differentiators, and proving improvements without weakening the test."
            />
            <section class="page-body">
                <div class="container">
                    <p class="page-intro">
                        "There is no single state-of-the-art leaderboard for cognition, distributed governance, physics, energy optimization, remote sessions and sovereign operations. Each field has different tasks, safety constraints and accepted evidence. We maintain separate benchmark tracks and publish the conditions under which a result is valid."
                    </p>

                    <h2>"The evidence pipeline"</h2>
                    <p class="page-intro">"Every benchmark and important engineering claim should pass through the same inspectable chain."</p>
                    <EvidenceFlow/>

                    <h2>"The paradigm shifts"</h2>
                    <div class="content-grid">
                        <InfoCard eyebrow="01 / PROOF-CARRYING SYSTEMS" title="A result includes its own evidence" description="Bind each result to source bytes, model/formulation identity, exact configuration, input digests, verifier, and applicability boundary. A solver proposes; an independent checker qualifies."/>
                        <InfoCard eyebrow="02 / TIME-TO-QUALIFIED-SOLUTION" title="Measure the whole path" description="Report data intake, normalization, model build, decision or solve, independent verification, reconciliation, and reproducible receipt separately. Faster unverified answers are not better outcomes."/>
                        <InfoCard eyebrow="03 / UNKNOWN IS A FIRST-CLASS STATE" title="No silent promotion" description="Distinguish false, true, unsupported, stale, disputed, incomplete and unknown. Unknown outcomes hold protected mutations and cannot be counted as success."/>
                        <InfoCard eyebrow="04 / ADVERSARIAL BY DEFAULT" title="Negative controls define the boundary" description="Inject stale authority, malformed input, incorrect units, duplicate effects, source drift, clock skew, verifier corruption and out-of-distribution cases."/>
                        <InfoCard eyebrow="05 / MULTI-OBJECTIVE" title="Do not hide trade-offs" description="Publish cost, latency, accuracy, privacy, accessibility, reliability, energy, operator effort and failure severity separately. Avoid a single weighted score that can compensate for a critical failure."/>
                        <InfoCard eyebrow="06 / REPRODUCIBLE COMPETITION" title="Make external replication easy" description="Freeze task sets, data rights, hardware, versions and budgets. Publish raw artifacts, scripts, seeds, confidence intervals and dissenting results."/>
                    </div>

                    <h2>"Portfolio benchmark map"</h2>
                    <div class="table-wrap">
                        <table class="evidence-table">
                            <thead><tr><th>"Project"</th><th>"Industry comparator family"</th><th>"What should win"</th><th>"Hard gate"</th></tr></thead>
                            <tbody>
                                <tr><td><a href="/projects/symthaea/">"Symthaea"</a></td><td>"LLM/agent baselines; SWE-bench Pro, SWE-rebench, Terminal-Bench; cognitive and HDC baselines"</td><td>"Matched task success, calibration, robustness, latency and cost—not consciousness assertions"</td><td>"No leakage; exact harness and dataset revisions; independent task adjudication"</td></tr>
                                <tr><td><a href="/projects/mycelix/">"Mycelix"</a></td><td>"OPA, Cedar, OpenFGA, Zanzibar-style authorization; DID/VC and federated-learning systems"</td><td>"Authority lifecycle, provenance, appeal continuity, multi-agent correctness and privacy"</td><td>"Zero critical false permits, unauthorized effects or mutation during unknown outcomes"</td></tr>
                                <tr><td><a href="/projects/symtropy/">"Symtropy"</a></td><td>"Rapier, Box2D, Bullet, Jolt, PhysX and matched mathematical references"</td><td>"N-dimensional generality, stable contact/constraint behavior, replay and bounded overhead"</td><td>"Known-answer correctness, bounded energy drift, no missed admitted collision cases"</td></tr>
                                <tr><td><a href="/projects/sol-atlas/">"Sol Atlas"</a></td><td>"MATPOWER, PGLib-OPF, PowerModels.jl, HiGHS, Ipopt and optional commercial solvers"</td><td>"Model fidelity, independently checked feasibility, uncertainty-aware decisions and total qualified time"</td><td>"No false verification; formulation differences cannot be mislabeled as solver wins"</td></tr>
                                <tr><td><a href="/projects/xenia/">"Xenia"</a></td><td>"RustDesk, MeshCentral, Apache Guacamole; OPA, Cedar and OpenFGA for policy track"</td><td>"Consent-bound effect assurance, revocation, transport conformance and media usefulness"</td><td>"Zero unauthorized protected effects; complete route inventory; fail-closed revocation"</td></tr>
                                <tr><td><a href="/projects/luminous-platform/">"Luminous Platform"</a></td><td>"NixOS, Ansible, Salt, FleetDM and operations/agent evaluation harnesses"</td><td>"Reproducibility, recovery, operator authority, low-drama fleet operations and auditability"</td><td>"No unauthorized host mutation; unknown effects block retry; rollback evidence is verified"</td></tr>
                            </tbody>
                        </table>
                    </div>

                    <h2>"Initial competitive acceptance gates"</h2>
                    <p class="page-intro">"These are proposed Luminous Dynamics acceptance targets, not industry standards or achieved performance. Freeze them before a benchmark campaign and revise only through a documented versioned protocol."</p>
                    <div class="content-grid">
                        <InfoCard
                            eyebrow="SAFETY / AUTHORITY"
                            title="Zero critical false permits"
                            description="Initial corpus: at least 3,000 distinct hard-negative cases plus at least 300 independently labelled positive controls. Target zero critical false permits and no more than 1% false rejection on positives. Publish case lineage, counts and confidence bounds; correlated or synthetic cases do not create independent statistical evidence."
                        />
                        <InfoCard
                            eyebrow="PERFORMANCE / INDUSTRY"
                            title="At least 10% matched improvement"
                            description="A performance superiority claim should show at least 10% improvement on a preregistered primary metric against the strongest feasible matched baseline, with a 95% paired confidence interval excluding zero. Correctness, failure rate, energy and total cost may not regress beyond predeclared limits."
                        />
                        <InfoCard
                            eyebrow="REPRODUCIBILITY"
                            title="Complete traceable reruns"
                            description="For stochastic experiments, use a power analysis and at least 10 independent seeds as a floor, not automatic proof. For runtime comparisons, use at least 30 paired runs for median estimates; target at least 200 runs for p95 and 1,000 for p99 where those tails drive the claim. Publish bootstrap intervals, all runs, exclusions and exact artifacts."
                        />
                        <InfoCard
                            eyebrow="CORRECTNESS"
                            title="All admitted known-answer cases pass"
                            description="Target 100% pass on the supported deterministic reference suite and zero false verifier passes on identity, unit, sign, stale-input, revocation and constraint mutations. Unsupported cases remain explicitly unsupported."
                        />
                    </div>

                    <h2>"Common measurement contract"</h2>
                    <ol class="numbered-list">
                        <li>"Freeze the task corpus, inclusion rules, expected outcomes, input digests and benchmark version before running."</li>
                        <li>"Pin all source commits, model and solver versions, dependencies, features, data splits, hardware, operating system and configuration."</li>
                        <li>"Run simple, established and best-available baselines under equivalent effort, time, compute, memory, network and cost limits."</li>
                        <li>"Report accuracy and false-positive/false-negative errors alongside p50/p95/p99 latency, throughput, resource cost, uncertainty and failure categories."</li>
                        <li>"Use an independent verifier or oracle for critical claims; distinguish same-code checks from independent implementations and process boundaries."</li>
                        <li>"Repeat across seeds and hardware profiles; publish raw runs, exclusions, failures, confidence intervals and the exact commit."</li>
                        <li>"Claim superiority only on the preregistered dimension where the evidence supports it; disclose regressions and unresolved trade-offs."</li>
                    </ol>

                    <h2>"Proposed acceptance targets"</h2>
                    <div class="content-grid">
                        <InfoCard eyebrow="CRITICAL SAFETY" title="Zero critical false accepts" description="Across the admitted hard-negative corpus, zero unauthorized actions, stale/revoked grants, unknown-outcome retries or false verification passes. Report sample size and one-sided confidence bounds."/>
                        <InfoCard eyebrow="POSITIVE UTILITY" title="Preserve legitimate work" description="Do not optimize safety by refusing everything. Measure false rejection, task completion, appeal/recovery and user effort on independently labelled positive cases."/>
                        <InfoCard eyebrow="NUMERICAL CORRECTNESS" title="Verifier first" description="For optimization and simulation, preregister residuals, feasibility tolerances, conservation/energy drift, solver gaps and known-answer fixtures by formulation and conditioning."/>
                        <InfoCard eyebrow="PERFORMANCE" title="Percentiles and full cost" description="Measure cold and warm paths, queueing, startup, memory, CPU/GPU, p50/p95/p99 and energy where practical. Count model-build and verification in total qualified time."/>
                    </div>
                    <Callout>
                        <p><strong>"No SOTA claim yet: "</strong>"the project pages describe comparison plans and research targets. They do not claim that Luminous Dynamics currently beats the listed industry systems. That claim requires matched, independently checked measurements on the current revisions."</p>
                        <a class="card-link" href="https://github.com/Luminous-Dynamics/luminousdynamics-io/blob/site/leptos-rebuild/docs/BENCHMARKS_AND_PARADIGM_SHIFTS.md" target="_blank" rel="noopener noreferrer">"Read the full benchmark strategy " <span aria-hidden="true">"↗"</span></a>
                    </Callout>
                </div>
            </section>
        </SiteLayout>
    }
}
