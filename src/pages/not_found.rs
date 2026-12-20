use leptos::prelude::*;

use crate::components::SiteLayout;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <SiteLayout>
            <section class="page-hero">
                <div class="container">
                    <p class="eyebrow">"404 / Not found"</p>
                    <h1>"This page is not here."</h1>
                    <p class="hero-lede">"The address may have changed. The current site and project index are available below."</p>
                    <a class="button button-primary" href="/">"Return to the home page " <span aria-hidden="true">"→"</span></a>
                </div>
            </section>
        </SiteLayout>
    }
}
