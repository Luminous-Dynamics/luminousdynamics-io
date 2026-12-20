use leptos::prelude::*;
use leptos_meta::{Meta, Title};

use crate::components::{PageHero, SiteLayout};

#[component]
pub fn AboutPage() -> impl IntoView {
    view! {
        <Title text="About — Luminous Dynamics"/>
        <Meta name="description" content="The mission, working principles and accountability commitments of Luminous Dynamics."/>
        <SiteLayout>
            <PageHero
                eyebrow="About the organization"
                title="Technology should expand human agency, not concentrate it."
                description="Luminous Dynamics is an independent, founder-led research and engineering effort building open systems for cognition, coordination, simulation and resilient computing."
            />
            <section class="page-body">
                <div class="container">
                    <p class="page-intro">
                        "We work across disciplines because many important problems sit between them: how software earns trust, how systems preserve consent, how computation can be inspected, how communities coordinate without surrendering local agency and how models remain accountable to the world they represent."
                    </p>
                    <h2>"Working principles"</h2>
                    <div class="principle-list">
                        <div class="principle"><strong>"Truth over spectacle"</strong><span>"Claims should match evidence, and corrections should remain visible."</span></div>
                        <div class="principle"><strong>"Consent before control"</strong><span>"Powerful operations require explicit authority, clear scope and revocation paths."</span></div>
                        <div class="principle"><strong>"Dignity without gatekeeping"</strong><span>"Systems should minimize unnecessary surveillance, exclusion and irreversible dependency."</span></div>
                        <div class="principle"><strong>"Sovereignty with responsibility"</strong><span>"People and communities need meaningful control, portability and accountability."</span></div>
                        <div class="principle"><strong>"Reproducibility over mystique"</strong><span>"Methods, fixtures, limitations and software revisions should be inspectable."</span></div>
                        <div class="principle"><strong>"Repair over discard"</strong><span>"Failures should lead to disclosure, remediation and learning."</span></div>
                        <div class="principle"><strong>"Pluralism without domination"</strong><span>"Different perspectives can coexist without granting one model or authority unchecked control."</span></div>
                        <div class="principle"><strong>"Flourishing within real limits"</strong><span>"Human and ecological well-being matter, and physical constraints still matter."</span></div>
                    </div>
                    <h2>"What we are—and are not"</h2>
                    <ul class="plain-list">
                        <li>"We are an independent research and engineering effort that publishes work through public repositories."</li>
                        <li>"We are not presenting every repository as a finished product or every prototype as a deployable service."</li>
                        <li>"We do not claim that our software proves artificial consciousness, general intelligence or regulatory compliance by default."</li>
                        <li>"Project licensing, contributor rights and commercial terms are determined by each repository and any applicable written agreement."</li>
                        <li>"Funding relationships should have clear scope, deliverables, reporting and intellectual-property terms."</li>
                    </ul>
                    <h2>"Explore and contribute"</h2>
                    <p>"Our public GitHub organization is the canonical index for source code, project documentation and contribution pathways. Start with the organization profile, then read the current README and status notes for the project you want to evaluate."</p>
                    <div class="hero-actions">
                        <a class="button button-primary" href="https://github.com/Luminous-Dynamics/.github/blob/main/profile/README.md" target="_blank" rel="noopener noreferrer">"Organization profile ↗"</a>
                        <a class="button button-quiet" href="https://github.com/orgs/Luminous-Dynamics/discussions" target="_blank" rel="noopener noreferrer">"Join a discussion ↗"</a>
                    </div>
                </div>
            </section>
        </SiteLayout>
    }
}
