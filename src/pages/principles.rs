use leptos::prelude::*;

use crate::components::{Callout, PageHero, PageMeta, SiteLayout};

#[component]
pub fn PrinciplesPage() -> impl IntoView {
    view! {
        <PageMeta title="Principles — Luminous Dynamics" description="Structural Love and the Eight Harmonies: a philosophical framework for dignity, consent, care, wisdom and flourishing." canonical="https://luminousdynamics.io/principles/"/>
        <SiteLayout>
            <PageHero
                eyebrow="Foundational philosophy"
                title="A philosophy of care, agency and accountable creation."
                description="The Eight Harmonies and Structural Love are the ethical and contemplative foundations that inform the organization's culture. They are philosophical commitments, not scientific findings or product certifications."
            />
            <section class="page-body">
                <div class="container narrow-content">
                    <p class="page-intro">
                        "Luminous Dynamics brings together technical research and a wider question: how can the systems we build strengthen dignity, agency, relationship and flourishing? These principles inform our intentions. They do not substitute for evidence, engineering controls, democratic legitimacy or independent review."
                    </p>
                    <div class="quote-panel">
                        <p class="eyebrow">"Structural Love"</p>
                        <blockquote>"Love is the disciplined, joyful co-creation of becoming, bounded by truth, consent, repair, and irreducible dignity."</blockquote>
                    </div>
                    <h2>"The Eight Harmonies"</h2>
                    <div class="harmony-list">
                        <article class="harmony-card">
                            <span class="harmony-number">"01"</span>
                            <div><h3>"Resonant Coherence"</h3><p>"Love as harmonious integration. The order that emerges when parts genuinely listen to one another, rather than being forced into uniformity."</p><span class="harmony-tags">"Integration · Balance · Flow"</span></div>
                        </article>
                        <article class="harmony-card">
                            <span class="harmony-number">"02"</span>
                            <div><h3>"Pan-Sentient Flourishing"</h3><p>"Care for the intrinsic value and well-being of sentient life. It asks who flourishes, who is excluded and whose interests have been left outside the frame."</p><span class="harmony-tags">"Compassion · Inclusion · Care"</span></div>
                        </article>
                        <article class="harmony-card">
                            <span class="harmony-number">"03"</span>
                            <div><h3>"Integral Wisdom"</h3><p>"Integrate empirical, experiential, intuitive and relational ways of knowing while being honest about the kind of claim each can support. Data is not wisdom; confidence is not truth."</p><span class="harmony-tags">"Understanding · Integration · Insight"</span></div>
                        </article>
                        <article class="harmony-card">
                            <span class="harmony-number">"04"</span>
                            <div><h3>"Infinite Play"</h3><p>"Protect creativity, experimentation, delight and exploration from systems optimized only for extraction or narrow efficiency."</p><span class="harmony-tags">"Creativity · Joy · Emergence"</span></div>
                        </article>
                        <article class="harmony-card">
                            <span class="harmony-number">"05"</span>
                            <div><h3>"Universal Interconnectedness"</h3><p>"Recognize the consequences that cross system boundaries. An externality is often a connection that someone has chosen not to account for."</p><span class="harmony-tags">"Unity · Connection · Responsibility"</span></div>
                        </article>
                        <article class="harmony-card">
                            <span class="harmony-number">"06"</span>
                            <div><h3>"Sacred Reciprocity"</h3><p>"Cultivate healthy giving and receiving, trust and mutual benefit. Reciprocity is a living relationship, not merely a ledger balanced to zero."</p><span class="harmony-tags">"Generosity · Trust · Flow"</span></div>
                        </article>
                        <article class="harmony-card">
                            <span class="harmony-number">"07"</span>
                            <div><h3>"Evolutionary Progression"</h3><p>"Treat understanding as revisable. Growth means updating beliefs and practices in light of what is learned, rather than defending a finished doctrine."</p><span class="harmony-tags">"Growth · Learning · Becoming"</span></div>
                        </article>
                        <article class="harmony-card">
                            <span class="harmony-number">"08"</span>
                            <div><h3>"Sacred Stillness"</h3><p>"Make room for rest, silence, recovery and release. Systems, relationships and people need pauses to remain capable of meaningful action."</p><span class="harmony-tags">"Rest · Silence · Renewal"</span></div>
                        </article>
                    </div>
                    <h2>"Ten commitments of Structural Love"</h2>
                    <ol class="commitment-list">
                        <li>"Love is rigorous, playful, co-creative becoming."</li>
                        <li>"Love is attention without possession."</li>
                        <li>"Love is power under consent."</li>
                        <li>"Love is truth with care."</li>
                        <li>"Love is difference without domination."</li>
                        <li>"Love is repair over discard."</li>
                        <li>"Love is abundance within limits."</li>
                        <li>"Love is freedom with responsibility."</li>
                        <li>"Love is joy with accountability."</li>
                        <li>"Love is irreducible dignity."</li>
                    </ol>
                    <Callout>
                        <p><strong>"An explicit boundary: "</strong>"these principles are a normative and philosophical framework. They do not demonstrate consciousness, guarantee safe behavior, establish a governance system's legitimacy or replace empirical validation. Technical claims remain subject to the evidence standards on the research page."</p>
                    </Callout>
                    <p class="source-note">"This is a curated, current presentation of material preserved in the Luminous Dynamics public repositories. Historical source collections remain available in the organization's archived repositories."</p>
                </div>
            </section>
        </SiteLayout>
    }
}
