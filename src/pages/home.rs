use leptos::prelude::*;

use crate::components::{InfoCard, ProjectCard, SiteLayout, PageMeta};

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <PageMeta
            title="Luminous Dynamics — Independent Research & Open Systems Engineering"
            description="Independent, open-source research in cognitive systems, decentralized coordination, resilient computing and simulation."
            canonical="https://luminousdynamics.io/"
        />
        <SiteLayout>
            <section class="hero">
                <div class="container hero-grid">
                    <div class="hero-copy">
                        <p class="eyebrow"><span class="eyebrow-dot"></span> "Independent research · Open engineering"</p>
                        <h1>"Build systems people can " <em>"inspect, question and trust."</em></h1>
                        <p class="hero-lede">
                            "Luminous Dynamics develops open-source research systems across cognitive architectures, decentralized coordination, resilient computing and simulation. We turn ambitious ideas into inspectable software, reproducible experiments and clearly bounded claims."
                        </p>
                        <div class="hero-actions">
                            <a class="button button-primary" href="/projects/">"Explore the work " <span aria-hidden="true">"→"</span></a>
                            <a class="button button-quiet" href="/funding/">"Fund independent research"</a>
                        </div>
                        <div class="hero-notes" aria-label="Working principles">
                            <span>"Open source"</span>
                            <span>"Evidence-led"</span>
                            <span>"Privacy-aware"</span>
                            <span>"Independent"</span>
                        </div>
                    </div>
                    <div class="hero-visual" aria-label="Connected research areas">
                        <div class="visual-orbit orbit-one"></div>
                        <div class="visual-orbit orbit-two"></div>
                        <div class="visual-orbit orbit-three"></div>
                        <div class="visual-core">
                            <span>"LD"</span>
                            <small>"RESEARCH" <br/> "TO REALITY"</small>
                        </div>
                        <div class="visual-node node-one"><i></i><span>"Cognition"</span></div>
                        <div class="visual-node node-two"><i></i><span>"Coordination"</span></div>
                        <div class="visual-node node-three"><i></i><span>"Simulation"</span></div>
                        <div class="visual-node node-four"><i></i><span>"Resilience"</span></div>
                        <div class="visual-caption">"A connected portfolio of independent research programmes"</div>
                    </div>
                </div>
            </section>

            <section class="trust-strip">
                <div class="container trust-grid">
                    <div><strong>"Public code"</strong><span>"Repositories and working notes are inspectable."</span></div>
                    <div><strong>"Honest maturity"</strong><span>"Experiments, prototypes and deployments are distinguished."</span></div>
                    <div><strong>"Reproducibility"</strong><span>"Evidence should be traceable to methods and specific revisions."</span></div>
                </div>
            </section>

            <section class="section">
                <div class="container">
                    <div class="section-heading">
                        <div>
                            <p class="eyebrow">"Research areas"</p>
                            <h2>"Four connected lines of work."</h2>
                        </div>
                        <a class="text-link" href="/projects/">"See all projects " <span aria-hidden="true">"→"</span></a>
                    </div>
                    <div class="area-grid">
                        <InfoCard
                            eyebrow="01 / COGNITIVE SYSTEMS"
                            title="Verifiable cognition"
                            description="Experimental cognitive architectures, hyperdimensional representations, continuous-time dynamics and privacy-preserving computation."
                        />
                        <InfoCard
                            eyebrow="02 / COORDINATION"
                            title="Decentralized coordination"
                            description="Identity, consent, credentials and commons infrastructure designed for local agency and accountable collaboration."
                        />
                        <InfoCard
                            eyebrow="03 / COMPUTING"
                            title="Sovereign computing"
                            description="Reproducible infrastructure, software trust policy, recovery and consent-first system operations."
                        />
                        <InfoCard
                            eyebrow="04 / SIMULATION"
                            title="Simulation & physical systems"
                            description="Reusable geometry and physics, energy-transition visualization and physics-honest experimental modelling."
                        />
                    </div>
                </div>
            </section>

            <section class="section section-dark">
                <div class="container">
                    <div class="section-heading section-heading-light">
                        <div>
                            <p class="eyebrow">"Selected projects"</p>
                            <h2>"Research you can inspect."</h2>
                        </div>
                        <a class="text-link text-link-light" href="/projects/">"Portfolio overview " <span aria-hidden="true">"→"</span></a>
                    </div>
                    <div class="project-list">
                        <a class="project-row" href="https://github.com/Luminous-Dynamics/symthaea">
                            <span class="project-type">"COGNITIVE ARCHITECTURE"</span>
                            <strong>"Symthaea"</strong>
                            <span>"HDC, continuous-time dynamics, cognitive instrumentation and ZK verification."</span>
                            <b aria-hidden="true">"↗"</b>
                        </a>
                        <a class="project-row" href="https://github.com/Luminous-Dynamics/mycelix">
                            <span class="project-type">"DECENTRALIZED INFRASTRUCTURE"</span>
                            <strong>"Mycelix"</strong>
                            <span>"Agent-centric identity, consent, credentials and experimental commons coordination."</span>
                            <b aria-hidden="true">"↗"</b>
                        </a>
                        <a class="project-row" href="https://github.com/Luminous-Dynamics/symtropy">
                            <span class="project-type">"MATH & SIMULATION"</span>
                            <strong>"Symtropy"</strong>
                            <span>"N-dimensional geometry, physics and state-coupled simulation."</span>
                            <b aria-hidden="true">"↗"</b>
                        </a>
                        <a class="project-row" href="https://github.com/Luminous-Dynamics/xenia-peer">
                            <span class="project-type">"SECURE COMMUNICATIONS"</span>
                            <strong>"Xenia"</strong>
                            <span>"Consent-first peer-to-peer remote sessions; pre-alpha research software."</span>
                            <b aria-hidden="true">"↗"</b>
                        </a>
                        <a class="project-row" href="https://github.com/Luminous-Dynamics/sol-atlas-leptos">
                            <span class="project-type">"ENERGY SYSTEMS"</span>
                            <strong>"Sol Atlas"</strong>
                            <span>"Interactive visualization of energy infrastructure and transition scenarios."</span>
                            <b aria-hidden="true">"↗"</b>
                        </a>
                    </div>
                    <p class="section-footnote">"Project maturity varies. Repository documentation is the source of truth for current status, limitations and reproducibility instructions."</p>
                </div>
            </section>

            <section class="section">
                <div class="container method-grid">
                    <div>
                        <p class="eyebrow">"How we work"</p>
                        <h2>"Ambition, with a chain of evidence."</h2>
                        <p class="body-large">
                            "A useful idea is only the beginning. We want every important claim to connect to code, a test, an experiment or an independently reviewable result."
                        </p>
                        <a class="text-link" href="/research/">"Our research and evidence standards " <span aria-hidden="true">"→"</span></a>
                    </div>
                    <ol class="method-steps">
                        <li><span>"01"</span><div><strong>"Define the question"</strong><p>"State the hypothesis, scope, assumptions and failure conditions."</p></div></li>
                        <li><span>"02"</span><div><strong>"Build an inspectable artifact"</strong><p>"Publish the implementation, inputs, fixtures and version references."</p></div></li>
                        <li><span>"03"</span><div><strong>"Test and reproduce"</strong><p>"Separate local tests, internal reproductions and independent validation."</p></div></li>
                        <li><span>"04"</span><div><strong>"Disclose limitations"</strong><p>"Keep known gaps visible and update claims when evidence changes."</p></div></li>
                    </ol>
                </div>
            </section>

            <section class="funding-band">
                <div class="container funding-band-inner">
                    <div>
                        <p class="eyebrow">"Funding & collaboration"</p>
                        <h2>"Help turn promising research into independently tested infrastructure."</h2>
                        <p>"We welcome grant opportunities, research partnerships, technical review and support for open-source development."</p>
                    </div>
                    <a class="button button-light" href="/funding/">"Funding priorities " <span aria-hidden="true">"→"</span></a>
                </div>
            </section>
        </SiteLayout>
    }
}
