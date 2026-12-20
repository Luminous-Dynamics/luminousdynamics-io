use leptos::prelude::*;

use crate::components::{Callout, PageHero, PageMeta, SiteLayout};

#[component]
pub fn LibraryPage() -> impl IntoView {
    view! {
        <PageMeta title="The Luminous Library — Luminous Dynamics" description="A curated home for Luminous Dynamics philosophical writing, relational frameworks and historical project material." canonical="https://luminousdynamics.io/library/"/>
        <SiteLayout>
            <PageHero
                eyebrow="Writing and archives"
                title="The Luminous Library."
                description="A curated home for the philosophical writing, relational frameworks and historical explorations that helped shape Luminous Dynamics."
            />
            <section class="page-body">
                <div class="container">
                    <p class="page-intro">
                        "Some material previously appeared on separate websites whose domains are no longer controlled by Luminous Dynamics. Their public source repositories are preserved on GitHub; this site is the current public index. Old domains are intentionally not used as redirects or trusted links."
                    </p>
                    <div class="content-grid">
                        <article class="content-card">
                            <span class="status">"Philosophy archive"</span>
                            <h3>"Evolving Resonant Co-creationism"</h3>
                            <p>"A philosophical exploration of consciousness-first living, human–AI co-evolution and the Eight Harmonies. These works express a worldview and set of aspirations, not empirical proof of consciousness."</p>
                            <a href="https://github.com/Luminous-Dynamics/evolving-resonant-cocreationism" target="_blank" rel="noopener noreferrer">"Preserved source repository ↗"</a>
                        </article>
                        <article class="content-card">
                            <span class="status">"Relational framework"</span>
                            <h3>"Relational Harmonics"</h3>
                            <p>"An earlier presentation of the Eight Harmonies of Infinite Love. Its core ideas are curated on the principles page; the original site repository remains available as a historical record."</p>
                            <a href="https://github.com/Luminous-Dynamics/relationalharmonics" target="_blank" rel="noopener noreferrer">"Preserved source repository ↗"</a>
                        </article>
                        <article class="content-card">
                            <span class="status">"Concept archive"</span>
                            <h3>"Sacred Reciprocity"</h3>
                            <p>"An exploratory concept around reciprocal giving, gift circles and generous flow. It is retained as a philosophical and design exploration, not represented as a running service."</p>
                            <a href="https://github.com/Luminous-Dynamics/infin-love" target="_blank" rel="noopener noreferrer">"Preserved source repository ↗"</a>
                        </article>
                        <article class="content-card">
                            <span class="status">"Historical project"</span>
                            <h3>"Luminous Nix"</h3>
                            <p>"Earlier work exploring natural-language assistance for NixOS. Its history is preserved; current Nix-related development is represented by Nixward and Nix Signature Policy."</p>
                            <a href="https://github.com/Luminous-Dynamics/nixforhumanity-org" target="_blank" rel="noopener noreferrer">"Historical website source ↗"</a>
                        </article>
                        <article class="content-card">
                            <span class="status">"Historical research portal"</span>
                            <h3>"Mycelix research"</h3>
                            <p>"Earlier public pages covered Proof of Gradient Quality, decentralized coordination and governance risks. Current Mycelix maturity and disclosures are governed by the active project repository."</p>
                            <a href="https://github.com/Luminous-Dynamics/mycelix" target="_blank" rel="noopener noreferrer">"Current project source ↗"</a>
                        </article>
                        <article class="content-card">
                            <span class="status">"Historical vision"</span>
                            <h3>"Terra Lumina and Terra Atlas"</h3>
                            <p>"Earlier energy abundance and infrastructure visions informed later work. The current demonstrator is Sol Atlas; the older Terra Atlas MVP is deprecated."</p>
                            <a href="https://github.com/Luminous-Dynamics/sol-atlas-leptos" target="_blank" rel="noopener noreferrer">"Current Sol Atlas source ↗"</a>
                        </article>
                    </div>
                    <h2>"What this archive is for"</h2>
                    <p class="page-intro">"The archive preserves intellectual history and makes it easier to follow the evolution of ideas. It does not elevate every historical proposition to a current organizational commitment or technical result. Where current research, software status or safety disclosures exist, those current project records take precedence."</p>
                    <Callout>
                        <p><strong>"Preservation rule: "</strong>"the public GitHub repository is the durable source record. The old domains may now be controlled by unrelated parties, so they must not be used as a source of authority, a redirect target, an email destination or an authentication origin."</p>
                    </Callout>
                </div>
            </section>
        </SiteLayout>
    }
}
