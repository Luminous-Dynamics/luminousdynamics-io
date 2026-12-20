use leptos::prelude::*;
use leptos_meta::{Meta, Title};

use crate::components::{Callout, PageHero, SiteLayout};

#[component]
pub fn FundingPage() -> impl IntoView {
    view! {
        <Title text="Funding & Partnerships — Luminous Dynamics"/>
        <Meta name="description" content="Funding priorities, research milestones and partnership opportunities at Luminous Dynamics."/>
        <SiteLayout>
            <PageHero
                eyebrow="Funding and partnerships"
                title="Fund the work between a promising idea and trusted infrastructure."
                description="Support makes room for sustained engineering, independent evaluation, security review, real-world testing and open documentation—not simply more features."
            />
            <section class="page-body">
                <div class="container">
                    <p class="page-intro">
                        "Luminous Dynamics is a founder-led independent research and engineering effort. We welcome conversations with research funders, open-source programmes, universities, public-interest technology organizations and technical collaborators."
                    </p>
                    <h2>"Priority research programmes"</h2>
                    <div class="funding-list">
                        <article class="funding-item">
                            <div><h3>"Verifiable cognitive systems"</h3><p>"Support Symthaea evaluation: independent reproduction of selected results, better benchmark methodology, construct-validity work and publication-ready research artifacts."</p></div>
                        </article>
                        <article class="funding-item">
                            <div><h3>"Decentralized coordination infrastructure"</h3><p>"Support Mycelix integration hardening: multi-agent testing, threat modelling, rights and appeal mechanisms, external security review and carefully scoped application pilots."</p></div>
                        </article>
                        <article class="funding-item">
                            <div><h3>"Sovereign and reproducible computing"</h3><p>"Support Nix and platform research: conformance suites, supply-chain trust evaluation, downgrade and recovery testing, reproducible builds and deployment documentation."</p></div>
                        </article>
                        <article class="funding-item">
                            <div><h3>"Simulation and energy systems"</h3><p>"Support Symtropy and Sol Atlas: benchmark validation, data provenance, sensitivity analysis, uncertainty reporting and reproducible scientific workflows."</p></div>
                        </article>
                        <article class="funding-item">
                            <div><h3>"Consent-first communications"</h3><p>"Support Xenia's pre-alpha research through independent protocol review, threat-model refinement, cross-platform testing and controlled operator-consent evaluation."</p></div>
                        </article>
                    </div>
                    <h2>"What funding would pay for"</h2>
                    <div class="content-grid">
                        <article class="content-card"><h3>"Dedicated research time"</h3><p>"Engineering, experiment design, documentation, maintenance and publication work that is difficult to sustain as unpaid work."</p></article>
                        <article class="content-card"><h3>"Independent validation"</h3><p>"External replication, security assessment, domain-expert review and adversarial testing."</p></article>
                        <article class="content-card"><h3>"Infrastructure and equipment"</h3><p>"Compute, test environments, build capacity, storage, hosting and physical test resources tied to agreed milestones."</p></article>
                        <article class="content-card"><h3>"Public research outputs"</h3><p>"Open benchmark suites, reproducibility packages, technical reports and maintained software releases."</p></article>
                    </div>
                    <h2>"How we approach a proposal"</h2>
                    <ol class="numbered-list">
                        <li>"Choose one bounded programme and define the problem, beneficiaries and baseline."</li>
                        <li>"Agree deliverables, milestones, evaluation criteria, staffing and a realistic budget."</li>
                        <li>"Identify the legal applicant, eligibility requirements, IP terms and reporting obligations before submission."</li>
                        <li>"Publish the results and limitations to the extent permitted by the funding agreement and applicable law."</li>
                    </ol>
                    <Callout>
                        <p><strong>"Eligibility and legal status: "</strong>"applicant identity, legal form, fiscal sponsorship (if any), tax treatment and grant eligibility must be stated accurately in each proposal. This website does not represent Luminous Dynamics as a nonprofit, charity or tax-exempt organization, and does not promise tax-deductible donations."</p>
                    </Callout>
                    <div class="funding-contact">
                        <h2>"Start a conversation"</h2>
                        <p>"For research collaboration, grant discussions and technical review, contact us through the public GitHub organization. For direct support of open-source work, see the support page."</p>
                        <div class="hero-actions">
                            <a class="button button-primary" href="https://github.com/orgs/Luminous-Dynamics/discussions" target="_blank" rel="noopener noreferrer">"Research and partnership discussion ↗"</a>
                            <a class="button button-quiet button-light-outline" href="https://ko-fi.com/luminousdynamics" target="_blank" rel="noopener noreferrer">"Support development ↗"</a>
                        </div>
                    </div>
                </div>
            </section>
        </SiteLayout>
    }
}
