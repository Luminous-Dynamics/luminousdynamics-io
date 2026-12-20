use leptos::prelude::*;

use crate::components::{Callout, InfoCard, PageHero, PageMeta, SiteLayout};

#[component]
pub fn ResearchPage() -> impl IntoView {
    view! {
        <PageMeta title="Research & Evidence — Luminous Dynamics" description="Research principles, evidence categories and reproducibility standards at Luminous Dynamics." canonical="https://luminousdynamics.io/research/"/>
        <SiteLayout>
            <PageHero
                eyebrow="Methods and evidence"
                title="Make claims that can survive inspection."
                description="We aim to publish enough context for another person to understand what was tested, reproduce it where practical, identify the limits and challenge the conclusion."
            />
            <section class="page-body">
                <div class="container">
                    <p class="page-intro">
                        "A benchmark number without a defined task, dataset, revision, baseline and reproduction procedure is not a reliable research result. Our public claims should be narrower than our aspirations and traceable to specific artifacts."
                    </p>
                    <h2>"Evidence maturity"</h2>
                    <div class="table-wrap">
                        <table class="evidence-table">
                            <thead><tr><th>"Category"</th><th>"Meaning"</th><th>"What it does not establish"</th></tr></thead>
                            <tbody>
                                <tr><td><strong>"Proposed"</strong></td><td>"A design, hypothesis or roadmap exists."</td><td>"That the feature is implemented or tested."</td></tr>
                                <tr><td><strong>"Implemented"</strong></td><td>"Code or a working artifact exists at a stated revision."</td><td>"Correctness across all conditions or deployment readiness."</td></tr>
                                <tr><td><strong>"Tested internally"</strong></td><td>"Specified tests pass in a documented environment."</td><td>"Independent replication, real-world robustness or security."</td></tr>
                                <tr><td><strong>"Reproduced internally"</strong></td><td>"The project team repeated a result using documented inputs and commands."</td><td>"External verification or generalization beyond the tested setup."</td></tr>
                                <tr><td><strong>"Independently reproduced"</strong></td><td>"An unaffiliated reviewer repeated the result from the published method or artifact."</td><td>"Universal validity or broader product assurance."</td></tr>
                                <tr><td><strong>"Externally reviewed"</strong></td><td>"A qualified third party reviewed a defined scope and supplied findings."</td><td>"Approval of unreviewed components or future revisions."</td></tr>
                                <tr><td><strong>"Deployed and used"</strong></td><td>"A system has been used in a stated operational setting."</td><td>"That it is safe or suitable for every setting."</td></tr>
                            </tbody>
                        </table>
                    </div>

                    <h2>"Public research records"</h2>
                    <p>
                        "The source repositories contain research catalogues, working manuscripts and experiment reports at different stages. The links below are entry points, not endorsements that every listed manuscript is complete, peer reviewed or accepted for publication."
                    </p>
                    <div class="content-grid">
                        <article class="content-card">
                            <span class="card-index">"SYMTHAEA / PAPER CATALOGUE"</span>
                            <h3>"Symthaea papers index"</h3>
                            <p>"A repository-level inventory of research directions and manuscript folders. The index identifies itself as last updated 18 April 2026 and includes drafts, archived work and historical status labels; verify the individual paper and its current revision before relying on it."</p>
                            <a class="card-link" href="https://github.com/Luminous-Dynamics/symthaea/blob/main/papers/PAPERS_INDEX.md" target="_blank" rel="noopener noreferrer">"Inspect the source index " <span aria-hidden="true">"↗"</span></a>
                        </article>
                        <article class="content-card">
                            <span class="card-index">"SYMTHAEA / EXPERIMENT REPORT"</span>
                            <h3>"Fractal Time Lab v0.5"</h3>
                            <p>"A seeded exploratory report (seed 42, 32 trials) that reports mixed results: two of five scorecards met their stated thresholds. Its own claim scope explicitly excludes physical proof, full IIT Phi and production scientific validation."</p>
                            <a class="card-link" href="https://github.com/Luminous-Dynamics/symthaea/blob/main/docs/experiments/fractal-time-lab/latest-report.md" target="_blank" rel="noopener noreferrer">"Inspect the experiment report " <span aria-hidden="true">"↗"</span></a>
                        </article>
                    </div>
                    <p class="source-note">
                        "These examples illustrate why we link directly to the source and preserve negative or inconclusive results. A project README, paper index or benchmark report can become stale; the exact commit, data, method and current status must be checked before citing a result."
                    </p>

                    <div class="callout">
                        <p><strong>"Reusable evidence record: "</strong>"projects can use a shared template to capture exact source revisions, inputs, configurations, execution receipts, pre-set thresholds, negative controls, review scope and limitations. It is a documentation contract, not a certification."</p>
                        <a class="card-link" href="https://github.com/Luminous-Dynamics/luminousdynamics-io/blob/site/leptos-rebuild/docs/RESEARCH_ARTIFACT_TEMPLATE.md" target="_blank" rel="noopener noreferrer">"Read the research artifact record template " <span aria-hidden="true">"↗"</span></a>
                        <a class="card-link" href="https://github.com/Luminous-Dynamics/luminousdynamics-io/blob/site/leptos-rebuild/docs/schemas/research-artifact.schema.json" target="_blank" rel="noopener noreferrer">"Machine-readable JSON Schema " <span aria-hidden="true">"↗"</span></a>
                        <a class="card-link" href="https://github.com/Luminous-Dynamics/luminousdynamics-io/blob/site/leptos-rebuild/docs/RESEARCH_SCHEMA_GUIDE.md" target="_blank" rel="noopener noreferrer">"Schema semantics and validation guide " <span aria-hidden="true">"↗"</span></a>
                    </div>

                    <h2>"Research commitments"</h2>
                    <div class="content-grid">
                        <InfoCard eyebrow="01 / ARTIFACTS" title="Reproducible artifacts" description="Prefer immutable commit references, exact commands, pinned fixtures, environment notes and checksums where relevant."/>
                        <InfoCard eyebrow="02 / ROBUSTNESS" title="Negative controls" description="Test not only successful paths but adversarial, malformed, stale, downgraded, ambiguous and failure cases."/>
                        <InfoCard eyebrow="03 / REVIEW" title="Independent challenge" description="Invite external replication, security review and methodological criticism. Internal tests are not independent audits."/>
                        <InfoCard eyebrow="04 / CORRECTION" title="Retractions and corrections" description="When a metric is wrong, contaminated or overstated, correct it visibly and explain what changed."/>
                    </div>
                    <h2>"Boundaries of interpretation"</h2>
                    <ul class="plain-list">
                        <li>"Consciousness-related instrumentation does not establish that a system is conscious."</li>
                        <li>"A cognitive benchmark does not establish general intelligence, general capability or alignment."</li>
                        <li>"A cryptographic primitive does not establish regulatory compliance or the security of an entire application."</li>
                        <li>"A passing test suite does not replace deployment testing, external review or operational monitoring."</li>
                        <li>"A simulation is not a measurement of the physical world; model outputs inherit their assumptions and data limits."</li>
                    </ul>
                    <Callout>
                        <p><strong>"Source of truth: "</strong>"each repository's current README, status file, security notes and CI results govern the status of that project. This page describes the organization's evidence policy, not a certification of any project."</p>
                    </Callout>
                </div>
            </section>
        </SiteLayout>
    }
}
