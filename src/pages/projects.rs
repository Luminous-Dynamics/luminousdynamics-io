use leptos::prelude::*;

use crate::components::{Callout, PageHero, ProjectCard, SiteLayout, PageMeta};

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
                        <ProjectCard
                            status="Active research"
                            category="COGNITIVE ARCHITECTURE"
                            title="Symthaea"
                            description="Hyperdimensional computing, continuous-time dynamics, cognitive instrumentation and privacy-preserving verification. The project does not claim to prove machine consciousness or AGI."
                            href="https://github.com/Luminous-Dynamics/symthaea"
                            link_label="Repository and honest status"
                        />
                        <ProjectCard
                            status="Pre-alpha"
                            category="DECENTRALIZED COORDINATION"
                            title="Mycelix"
                            description="Agent-centric identity, consent, credentials, governance and commons infrastructure on Holochain. Maturity varies by cluster; many components remain research-stage."
                            href="https://github.com/Luminous-Dynamics/mycelix"
                            link_label="Repository and maturity matrix"
                        />
                        <ProjectCard
                            status="Active engineering"
                            category="MATH & SIMULATION"
                            title="Symtropy"
                            description="Reusable N-dimensional geometry, physics and state-coupled simulation components for research, games and embodied systems."
                            href="https://github.com/Luminous-Dynamics/symtropy"
                            link_label="Repository and documentation"
                        />
                        <ProjectCard
                            status="Active engineering"
                            category="REPRODUCIBLE INFRASTRUCTURE"
                            title="Luminous Platform"
                            description="A portfolio of reproducible infrastructure and operating-system tools, including Nixward, Sovereign Boot and Luminous Edge. Safety and recovery boundaries are explicit design requirements."
                            href="https://github.com/Luminous-Dynamics/luminous-platform"
                            link_label="Architecture overview"
                        />
                        <ProjectCard
                            status="Pre-alpha"
                            category="SECURE COMMUNICATIONS"
                            title="Xenia"
                            description="Peer-to-peer remote-session software with cryptographic session integrity, operator roles and consent workflows. It is not a production-ready or independently audited security system."
                            href="https://github.com/Luminous-Dynamics/xenia-peer"
                            link_label="Application repository"
                        />
                        <ProjectCard
                            status="Research demonstrator"
                            category="ENERGY SYSTEMS"
                            title="Sol Atlas"
                            description="An interactive globe for exploring energy infrastructure, resource assumptions and transition scenarios. Simulated layers and planning concepts are not verified operating assets or investment offers."
                            href="https://github.com/Luminous-Dynamics/sol-atlas-leptos"
                            link_label="Repository and demonstrator"
                        />
                        <ProjectCard
                            status="Experimental research"
                            category="PHYSICS & EXPERIMENT DESIGN"
                            title="Spark Engine"
                            description="A Rust toolkit for investigating reported lattice-confinement-fusion anomalies through standard physics, uncertainty analysis and discriminating experiment design. It is a research tool, not a power source."
                            href="https://github.com/Luminous-Dynamics/spark-engine"
                            link_label="Repository and technical report"
                        />
                        <ProjectCard
                            status="Research demonstrator"
                            category="CREATIVE SYSTEMS"
                            title="Symthaea Muse"
                            description="Symbolic composition and music research focused on reproducible creative artifacts and transparent source material."
                            href="https://github.com/Luminous-Dynamics/symthaea"
                            link_label="Source repository"
                        />
                        <ProjectCard
                            status="Active research"
                            category="SOFTWARE TRUST"
                            title="Nix Signature Policy"
                            description="A deterministic reference evaluator and conformance suite for composable signature authorization, policy migration and rollback resistance in Nix."
                            href="https://github.com/Luminous-Dynamics/nix-signature-policy"
                            link_label="Repository and conformance tests"
                        />
                        <ProjectCard
                            status="Active engineering"
                            category="SYSTEM MANAGEMENT"
                            title="Nixward"
                            description="Evidence-bound NixOS management: observe, plan, validate, authorize, snapshot, apply, verify and recover. Cognitive signals are advisory, not machine-mutation authority."
                            href="https://github.com/Luminous-Dynamics/nixward"
                            link_label="Repository and architecture"
                        />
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
