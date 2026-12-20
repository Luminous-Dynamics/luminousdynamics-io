use leptos::prelude::*;

use crate::components::{Callout, InfoCard, PageMeta, SiteLayout};
use crate::content::{PROJECT_DETAILS, ProjectDetail};

fn detail(slug: &str) -> &'static ProjectDetail {
    PROJECT_DETAILS
        .iter()
        .find(|project| project.slug == slug)
        .expect("every project detail route must exist in PROJECT_DETAILS")
}

#[component]
pub fn ProjectDeepDivePage(project: &'static ProjectDetail) -> impl IntoView {
    let title = format!("{} — Luminous Dynamics", project.name);
    let description = project.summary.to_string();
    let canonical = format!("https://luminousdynamics.io/projects/{}/", project.slug);

    view! {
        <PageMeta title=title description=description canonical=canonical/>
        <SiteLayout>
            <section class="project-detail-hero">
                <div class="container">
                    <a class="back-link" href="/projects/">"← All projects"</a>
                    <p class="eyebrow">{project.category}</p>
                    <div class="project-detail-status">{project.maturity}</div>
                    <h1>{project.name}</h1>
                    <p class="hero-lede">{project.summary}</p>
                    <div class="hero-actions">
                        <a class="button button-primary" href=project.repository target="_blank" rel="noopener noreferrer">
                            "Inspect source repository ↗"
                        </a>
                        <a class="button button-quiet" href="/benchmarks/">"Benchmark strategy"</a>
                    </div>
                    <p class="source-note">"Status snapshot: " {project.snapshot_date} " · Source revision: " <code>{project.source_revision}</code></p>
                </div>
            </section>

            <section class="page-body">
                <div class="container">
                    <div class="project-detail-grid">
                        <section class="project-detail-main">
                            <p class="eyebrow">"ARCHITECTURE"</p>
                            <h2>"What it is"</h2>
                            <p class="detail-lede">{project.architecture}</p>

                            <h2>"The research and engineering shift"</h2>
                            <p>{project.paradigm_shift}</p>

                            <h2>"Where it meets the industry"</h2>
                            <p>{project.industry_comparison}</p>

                            <h2>"Benchmark programme"</h2>
                            <p class="section-footnote">"The targets below are proposed acceptance criteria, not reported achievements. A target becomes a result only when the exact revision, test corpus, baselines, environment and raw outputs are published."</p>
                            <div class="benchmark-track-list">
                                {project.benchmarks.iter().map(|track| view! {
                                    <article class="benchmark-track">
                                        <span class="card-index">{track.name}</span>
                                        <h3>{track.metric}</h3>
                                        <p>{track.target}</p>
                                        <small>{track.comparator}</small>
                                    </article>
                                }).collect_view()}
                            </div>

                            <h2>"External comparison references"</h2>
                            <p class="section-footnote">"These are comparator and standards references, not endorsements or proof of a completed head-to-head evaluation. Pin exact versions and configurations before benchmarking."</p>
                            <ul class="comparator-list">
                                {project.references.iter().map(|reference| view! {
                                    <li>
                                        <a href=reference.url target="_blank" rel="noopener noreferrer">
                                            {reference.name} <span aria-hidden="true">"↗"</span>
                                        </a>
                                        <p>{reference.comparison_note}</p>
                                    </li>
                                }).collect_view()}
                            </ul>

                            <h2>"Known limits and non-claims"</h2>
                            <p>{project.limitations}</p>

                            <h2>"Next research frontier"</h2>
                            <p>{project.next_frontier}</p>

                            <Callout>
                                <p><strong>"Evidence rule: "</strong>"A passing unit-test suite, a large repository, a successful demo or an internally reported benchmark does not establish independent validation, production readiness or superiority to the state of the art."</p>
                            </Callout>
                        </section>
                        <aside class="project-detail-aside">
                            <article class="content-card">
                                <span class="card-index">"PROJECT RECORD"</span>
                                <h3>{project.name}</h3>
                                <p><strong>"Current maturity"</strong></p>
                                <p>{project.maturity}</p>
                                <p><strong>"Source"</strong></p>
                                <a class="card-link" href=project.source_url target="_blank" rel="noopener noreferrer">{project.source_label} <span aria-hidden="true">"↗"</span></a>
                                <p><strong>"Exact source revision"</strong></p>
                                <p class="source-revision">{project.source_revision}</p>
                                <p><strong>"As documented"</strong></p>
                                <p>{project.snapshot_date}</p>
                            </article>
                            <InfoCard
                                eyebrow="PORTFOLIO STANDARD"
                                title="Proposed is not measured"
                                description="This page separates design ambition from implementation and published results. The source repository remains authoritative for its current state."
                            />
                            <InfoCard
                                eyebrow="COMPARE FAIRLY"
                                title="Matched tasks, visible failures"
                                description="Use identical inputs, configurations, hardware budgets, and independent result checks. Publish the full failure distribution."
                            />
                        </aside>
                    </div>
                </div>
            </section>
        </SiteLayout>
    }
}

#[component]
pub fn SymthaeaDetailPage() -> impl IntoView {
    view! { <ProjectDeepDivePage project=detail("symthaea")/> }
}

#[component]
pub fn MycelixDetailPage() -> impl IntoView {
    view! { <ProjectDeepDivePage project=detail("mycelix")/> }
}

#[component]
pub fn SymtropyDetailPage() -> impl IntoView {
    view! { <ProjectDeepDivePage project=detail("symtropy")/> }
}

#[component]
pub fn SolAtlasDetailPage() -> impl IntoView {
    view! { <ProjectDeepDivePage project=detail("sol-atlas")/> }
}

#[component]
pub fn XeniaDetailPage() -> impl IntoView {
    view! { <ProjectDeepDivePage project=detail("xenia")/> }
}

#[component]
pub fn PlatformDetailPage() -> impl IntoView {
    view! { <ProjectDeepDivePage project=detail("luminous-platform")/> }
}
