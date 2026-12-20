use leptos::prelude::*;

use crate::components::{Callout, InfoCard, PageHero, PageMeta, ProjectCard, SiteLayout};
use crate::content::PROJECTS;

#[component]
pub fn ProjectsPage() -> impl IntoView {
    view! {
        <PageMeta title="Projects — Luminous Dynamics" description="A current, evidence-conscious catalogue of Luminous Dynamics research and engineering projects." canonical="https://luminousdynamics.io/projects/"/>
        <SiteLayout>
            <PageHero
                eyebrow="Open portfolio"
                title="Projects and research systems."
                description="The projects below are independent repositories with different goals, licenses and maturity levels. Their own READMEs, release notes and test instructions govern the current status."
            />
            <section class="page-body">
                <div class="container">
                    <p class="page-intro">
                        "We do not treat repository size, test counts or a working demonstration as proof of production readiness. Each project should tell you what is implemented, what has been exercised, what remains experimental and what has not been independently reviewed."
                    </p>

                    <h2>"How to read project stages"</h2>
                    <p>
                        "These labels describe the kind of work underway. They are not quality ratings, security assessments, release promises or independent evidence grades."
                    </p>
                    <div class="content-grid">
                        <InfoCard
                            eyebrow="ACTIVE RESEARCH"
                            title="Questions and methods are being investigated"
                            description="The research direction, methods or interpretation may still change. This label does not imply a deployable product or a validated scientific conclusion."
                        />
                        <InfoCard
                            eyebrow="ACTIVE ENGINEERING"
                            title="Software is being built or maintained"
                            description="Implementation is ongoing. Release quality, security and suitability depend on the exact repository revision, tests, reviews and deployment evidence."
                        />
                        <InfoCard
                            eyebrow="PRE-ALPHA"
                            title="Early software, before release hardening"
                            description="Features, interfaces and architecture may be incomplete or change without compatibility guarantees. Do not assume production readiness."
                        />
                        <InfoCard
                            eyebrow="RESEARCH DEMONSTRATOR"
                            title="A bounded workflow or concept is demonstrated"
                            description="A demonstrator can make an idea inspectable without validating every intended use case, operational environment or underlying scientific assumption."
                        />
                        <InfoCard
                            eyebrow="EXPERIMENTAL RESEARCH"
                            title="Exploratory code, models or benchmarks"
                            description="Results remain provisional and may include failed hypotheses or negative controls. A computational result is not automatically evidence about the physical world."
                        />
                    </div>

                    <h2>"Project catalogue"</h2>
                    <div class="content-grid">
                        {PROJECTS.iter().map(|project| view! {
                            <ProjectCard
                                status=project.status
                                category=project.category
                                title=project.name
                                description=project.description
                                href=project.repository
                                link_label="Open source repository"
                                detail_href=match project.slug {
                                    "symthaea" => Some("/projects/symthaea/".to_string()),
                                    "mycelix" => Some("/projects/mycelix/".to_string()),
                                    "symtropy" => Some("/projects/symtropy/".to_string()),
                                    "sol-atlas" => Some("/projects/sol-atlas/".to_string()),
                                    "xenia" => Some("/projects/xenia/".to_string()),
                                    "luminous-platform" => Some("/projects/luminous-platform/".to_string()),
                                    _ => None,
                                }
                            />
                        }).collect_view()}
                    </div>
                    <Callout>
                        <p><strong>"Portfolio rule: "</strong>"a project is listed here because it has a public source repository, not because it is commercially available, certified, independently audited or ready for deployment."</p>
                    </Callout>
                    <p class="section-footnote">"Historical work such as Luminous Nix and the earlier Terra Atlas MVP is not described as a current product where a successor repository exists. Project-stage labels are editorial summaries; the current repository revision and its evidence records take precedence."</p>
                </div>
            </section>
        </SiteLayout>
    }
}
