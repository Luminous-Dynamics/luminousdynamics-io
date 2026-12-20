# Leptos portfolio and integration boundaries

## Organizational website

The canonical organization website is implemented entirely in Rust with Leptos 0.8 and leptos_static. It generates static HTML during the build and is delivered as a static site. No product daemon, database, Holochain conductor, third-party JavaScript bundle or runtime API is needed to read the organizational pages.

Current first-party routes:

| Route | Responsibility |
|---|---|
| / | Organizational overview and selected project portfolio |
| /projects/ | Typed project catalogue with explicit maturity wording and six detail links |
| /projects/{symthaea,mycelix,symtropy,sol-atlas,xenia,luminous-platform}/ | Static project deep dives: architecture, evidence snapshot, limitations and proposed benchmark tracks |
| /benchmarks/ | Cross-portfolio paradigm shifts, industry comparator families and proposed acceptance targets |
| /research/ | Evidence and reproducibility standards |
| /funding/ | Funding priorities and collaboration pathways |
| /principles/ | Structural Love and the Eight Harmonies as philosophical commitments |
| /library/ | Curated archive and preserved historical material |
| /about/ | Organization, values and accountability |
| /404.html | Branded static not-found page |

Shared components live in src/components.rs. Project cards use a typed registry in src/content.rs; the six detailed project profiles are also data in that registry. The homepage, catalogue and deep-dive routes use these shared definitions so names and status labels do not drift. A separate benchmark page states portfolio-wide research principles and comparator families. Page titles, descriptions, Open Graph/Twitter fields and canonical URLs are emitted from the shared PageMeta component. static/sitemap.xml and scripts/check_site.py must stay in parity with every generated route. The validator enforces raw HTML/CSS byte budgets, route integrity, unique titles, accessibility structure, safe external links and the restrictive CSP.

## Existing Leptos work in the ecosystem

| Existing work | What it is | What belongs on luminousdynamics.io |
|---|---|---|
| Mycelix Leptos UI / Core / Client | Shared application shells, navigation, status badges, tables, client helpers and Holochain-oriented integration | Borrow accessible component patterns and status vocabulary. Do not import the app crate: it is AGPL-licensed and coupled to Holochain/runtime concerns that the organization site does not need. |
| Mycelix Pulse | A separate Leptos/WASM messaging application with a credential broker and Holochain conductor integration | Project description, maturity and release documentation only. Keep messaging, identity, service worker, credential and conductor runtime in its own application/deployment. |
| Mycelix Praxis | A separate Leptos learning application with offline/PWA and Holochain integration | Project description, learning-research rationale and evidence. Keep curricula, learner state, offline cache, authentication and conductor integration in its own application. |
| Sol Atlas Leptos | Interactive spatial/energy-system visualization and scenario explorer | Project overview, data provenance standards and a link to the demonstrator. Keep the map, data ingestion and visualization runtime in Sol Atlas. |
| Symthaea UI | Cognitive-system/service instrumentation and research controls | Project overview, research papers and precise maturity disclosures. Keep local service control, instrumentation and sensitive traces out of the public organization site. |

The product applications should not be embedded as iframes or imported as runtime dependencies into the organizational site. Their routes, data models, authentication, PWA caches, API origins and release cycles are independent.

## Porting rule

Port the following kinds of work into the organization website:

- Stable explanatory content that helps visitors understand the organization, a project, a research question or a funding opportunity.
- Reusable design patterns after reviewing their licensing, accessibility and dependency footprint.
- Typed project metadata: repository, purpose, maturity label, evidence links, maintainer/release information and last-reviewed commit.
- Public research artifacts that can be rendered statically and are safe to expose without credentials or private telemetry.

Keep the following in product repositories:

- Application state, accounts, credentials, identity keys and private user data.
- Holochain clients/conductors, local daemons, WebSocket endpoints and service tokens.
- Real-time dashboards, operator consoles and privileged control surfaces.
- Interactive scientific or spatial tools whose code and data lifecycle are maintained by the product team.
- PWA manifests, service workers, offline caches and application-specific CSP/CORS policies.

## Design system direction

The organization website has a small independent design system: consistent page metadata, accessible skip navigation, responsive shell, page hero, information card, project card, status label and callout. Reusable status language is more important than reusing an entire framework crate.

Keep the system deliberately small until there are multiple real consumers. If shared public content later needs to feed multiple frontends, extract a versioned content schema or small Rust crate. Do not create a cross-project dependency now just to eliminate a few duplicated lines.

## Deployment independence

The organizational site must continue to serve if Pulse, Praxis, Symthaea, Mycelix, Sol Atlas or any other product backend is unavailable. Project links may point to a verified public product hostname when one exists; until then, use its GitHub repository or a project page on the organization site. A candidate DNS name is never a link destination until the service has passed its deployment and security checks.

## Licensing and provenance

Do not copy code from an existing product crate until its exact license and transitive dependency footprint have been reviewed. The Mycelix shared UI crate is AGPL-licensed and Holochain-coupled; this repository intentionally uses a separate, minimal Leptos component implementation. Content may be curated with attribution and source links, while product source remains authoritative in its originating repository.