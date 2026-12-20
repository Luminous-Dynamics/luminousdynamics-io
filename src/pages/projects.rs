use leptos::prelude::*;

use crate::components::{Callout, PageHero, ProjectCard, SiteLayout, PageMeta};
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
                    <div class="content-grid">
                        {PROJECTS.iter().map(|project| view! {
                            <ProjectCard
                                status=project.status
                                category=project.category
                                title=project.name
                                description=project.description
                                href=project.repository
                                link_label="Open source repository"
                            />
                        }).collect_view()}
                    </div>
                    <Callout>
                        <p><strong>"Portfolio rule: "</strong>"a project is listed here because it has a public source repository, not because it is commercially available, certified, independently audited or ready for deployment."</p>
                    </Callout>
                    <p class="section-footnote">"Historical work such as Luminous Nix and the earlier Terra Atlas MVP is not described as a current product where a successor repository exists."</p>
                </div>
            </section>
        </SiteLayout>
    }
}
