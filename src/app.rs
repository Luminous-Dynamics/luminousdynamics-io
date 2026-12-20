use leptos::prelude::*;
use leptos_meta::{Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    SsrMode,
    components::{FlatRoutes, Route, Router},
    path,
    static_routes::StaticRoute,
};

use crate::pages::{
    about::AboutPage,
    benchmarks::BenchmarksPage,
    funding::FundingPage,
    home::HomePage,
    library::LibraryPage,
    not_found::NotFoundPage,
    principles::PrinciplesPage,
    project_detail::{
        MycelixDetailPage, PlatformDetailPage, SolAtlasDetailPage, SymthaeaDetailPage,
        SymtropyDetailPage, XeniaDetailPage,
    },
    projects::ProjectsPage,
    research::ResearchPage,
};

pub fn shell(_options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="theme-color" content="#101b2b"/>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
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
                <Route path=path!("/research/") view=ResearchPage ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/benchmarks/") view=BenchmarksPage ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/projects/symthaea/") view=SymthaeaDetailPage ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/projects/mycelix/") view=MycelixDetailPage ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/projects/symtropy/") view=SymtropyDetailPage ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/projects/sol-atlas/") view=SolAtlasDetailPage ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/projects/xenia/") view=XeniaDetailPage ssr=SsrMode::Static(StaticRoute::new())/>
                <Route path=path!("/projects/luminous-platform/") view=PlatformDetailPage ssr=SsrMode::Static(StaticRoute::new())/>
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
