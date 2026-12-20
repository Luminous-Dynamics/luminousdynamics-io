use leptos::prelude::*;
use leptos_meta::{Meta, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{FlatRoutes, Route, Router},
    path,
    static_routes::StaticRoute,
    SsrMode,
};

use crate::pages::{
    about::AboutPage,
    funding::FundingPage,
    home::HomePage,
    library::LibraryPage,
    not_found::NotFoundPage,
    principles::PrinciplesPage,
    projects::ProjectsPage,
    research::ResearchPage,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="theme-color" content="#101b2b"/>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
                <link rel="canonical" href="https://luminousdynamics.io/"/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="ld-site" href="/styles.css"/>
        <Title text="Luminous Dynamics — Independent Research & Open Systems Engineering"/>
        <Meta
            name="description"
            content="Luminous Dynamics develops open-source research systems across cognitive architectures, decentralized coordination, resilient computing and simulation."
        />
        <Meta property="og:type" content="website"/>
        <Meta property="og:url" content="https://luminousdynamics.io/"/>
        <Meta property="og:title" content="Luminous Dynamics"/>
        <Meta property="og:description" content="Verifiable systems. Shared infrastructure. Human flourishing."/>

        <Router>
            <FlatRoutes fallback=|| view! { <NotFoundPage/> }>
                <Route
                    path=path!("/")
                    view=HomePage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/projects/")
                    view=ProjectsPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/research/")
                    view=ResearchPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/funding/")
                    view=FundingPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/principles/")
                    view=PrinciplesPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/library/")
                    view=LibraryPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
                <Route
                    path=path!("/about/")
                    view=AboutPage
                    ssr=SsrMode::Static(StaticRoute::new())
                />
            </FlatRoutes>
        </Router>
    }
}
