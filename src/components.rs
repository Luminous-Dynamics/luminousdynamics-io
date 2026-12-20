use leptos::prelude::*;
use leptos_meta::{Link as HeadLink, Meta, Title};

#[component]
pub fn PageMeta(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(into)] canonical: String,
) -> impl IntoView {
    view! {
        <Title text=title.clone()/>
        <Meta name="description" content=description.clone()/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:site_name" content="Luminous Dynamics"/>
        <Meta property="og:locale" content="en_US"/>
        <Meta property="og:title" content=title.clone()/>
        <Meta property="og:description" content=description.clone()/>
        <Meta property="og:url" content=canonical.clone()/>
        <Meta name="twitter:card" content="summary"/>
        <Meta name="twitter:title" content=title/>
        <Meta name="twitter:description" content=description/>
        <HeadLink rel="canonical" href=canonical/>
    }
}

#[component]
pub fn SiteLayout(children: Children) -> impl IntoView {
    view! {
        <a class="skip-link" href="#main-content">"Skip to content"</a>
        <SiteHeader/>
        <main id="main-content">
            {children()}
        </main>
        <SiteFooter/>
    }
}

#[component]
pub fn SiteHeader() -> impl IntoView {
    view! {
        <header class="site-header">
            <div class="container nav-shell">
                <a class="brand" href="/" aria-label="Luminous Dynamics home">
                    <span class="brand-mark" aria-hidden="true">"LD"</span>
                    <span class="brand-name">"Luminous Dynamics"</span>
                </a>
                <nav class="nav-links" aria-label="Main navigation">
                    <a href="/projects/">"Projects"</a>
                    <a href="/research/">"Research"</a>
                    <a href="/benchmarks/">"Benchmarks"</a>
                    <a href="/funding/">"Funding"</a>
                    <a href="/principles/">"Principles"</a>
                    <a href="/library/">"Library"</a>
                    <a href="/about/">"About"</a>
                    <a class="nav-github" href="https://github.com/Luminous-Dynamics" target="_blank" rel="noopener noreferrer">
                        "GitHub " <span aria-hidden="true">"↗"</span>
                    </a>
                </nav>
            </div>
        </header>
    }
}

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="container footer-main">
                <div>
                    <a class="brand brand-footer" href="/">
                        <span class="brand-mark" aria-hidden="true">"LD"</span>
                        <span class="brand-name">"Luminous Dynamics"</span>
                    </a>
                    <p>"Independent research and open systems engineering."</p>
                </div>
                <nav class="footer-links" aria-label="Footer navigation">
                    <a href="/projects/">"Projects"</a>
                    <a href="/research/">"Research"</a>
                    <a href="/benchmarks/">"Benchmarks"</a>
                    <a href="/funding/">"Funding"</a>
                    <a href="/principles/">"Principles"</a>
                    <a href="/library/">"Library"</a>
                    <a href="/about/">"About"</a>
                    <a href="https://github.com/Luminous-Dynamics" target="_blank" rel="noopener noreferrer">"GitHub ↗"</a>
                </nav>
            </div>
            <div class="container footer-bottom">
                <span>"© 2026 Luminous Dynamics"</span>
                <span>"Truth · Dignity · Flourishing · Sovereignty"</span>
                <a href="https://ko-fi.com/luminousdynamics" target="_blank" rel="noopener noreferrer">"Support open work ↗"</a>
            </div>
        </footer>
    }
}

#[component]
pub fn PageHero(
    #[prop(into)] eyebrow: String,
    #[prop(into)] title: String,
    #[prop(into)] description: String,
) -> impl IntoView {
    view! {
        <section class="page-hero">
            <div class="container">
                <p class="eyebrow">{eyebrow}</p>
                <h1>{title}</h1>
                <p class="hero-lede">{description}</p>
            </div>
        </section>
    }
}

#[component]
pub fn ProjectCard(
    #[prop(into)] status: String,
    #[prop(into)] category: String,
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(into)] href: String,
    #[prop(into)] link_label: String,
    #[prop(into)] detail_href: String,
) -> impl IntoView {
    view! {
        <article class="content-card project-card">
            <div class="card-topline">
                <span class="status">{status}</span>
                <span class="card-index">{category}</span>
            </div>
            <h3>{title}</h3>
            <p>{description}</p>
            {(!detail_href.is_empty()).then(|| view! {
                <a class="card-link" href=detail_href.clone()>"Read project deep dive " <span aria-hidden="true">"→"</span></a>
            })}
            <a class="card-link" href={href} target="_blank" rel="noopener noreferrer">
                {link_label} <span aria-hidden="true">"↗"</span>
            </a>
        </article>
    }
}

#[component]
pub fn InfoCard(
    #[prop(into)] eyebrow: String,
    #[prop(into)] title: String,
    #[prop(into)] description: String,
) -> impl IntoView {
    view! {
        <article class="content-card">
            <span class="card-index">{eyebrow}</span>
            <h3>{title}</h3>
            <p>{description}</p>
        </article>
    }
}

#[component]
pub fn Callout(children: Children) -> impl IntoView {
    view! {
        <aside class="callout">
            {children()}
        </aside>
    }
}

#[component]
pub fn EvidenceFlow() -> impl IntoView {
    view! {
        <ol class="evidence-flow" aria-label="Proof-carrying engineering workflow">
            <li>
                <span class="evidence-flow-number">"01"</span>
                <div>
                    <strong>"Question and scope"</strong>
                    <p>"State a falsifiable claim, intended decision, limitations and failure conditions."</p>
                </div>
            </li>
            <li>
                <span class="evidence-flow-number">"02"</span>
                <div>
                    <strong>"Freeze provenance"</strong>
                    <p>"Bind source revision, inputs, data rights, configuration, baselines and thresholds."</p>
                </div>
            </li>
            <li>
                <span class="evidence-flow-number">"03"</span>
                <div>
                    <strong>"Authorize and execute"</strong>
                    <p>"Run within a bounded authority and resource budget; retain exact commands and raw outputs."</p>
                </div>
            </li>
            <li>
                <span class="evidence-flow-number">"04"</span>
                <div>
                    <strong>"Observe independently"</strong>
                    <p>"Use a verifier or observer that does not simply trust the system's success response."</p>
                </div>
            </li>
            <li>
                <span class="evidence-flow-number">"05"</span>
                <div>
                    <strong>"Reconcile outcomes"</strong>
                    <p>"Separate pass, fail, blocked, stale, disputed and unknown. Unknown is never silently promoted."</p>
                </div>
            </li>
            <li>
                <span class="evidence-flow-number">"06"</span>
                <div>
                    <strong>"Publish the receipt"</strong>
                    <p>"Record exact revisions, digests, raw results, uncertainty, review scope and reproducible instructions."</p>
                </div>
            </li>
        </ol>
    }
}

