# Luminous Dynamics — public website

The canonical organizational website for **https://luminousdynamics.io**.

This repository builds a multi-page website with **Leptos 0.8** and **leptos_static**. It generates ordinary, crawlable HTML files at build time; Cloudflare Pages serves the result from the dist/ directory.

## Architecture

- Rust and Leptos components are the source for every first-party page.
- leptos_static renders the declared routes to static HTML during the build.
- No Node package manager, database, API server or long-lived Rust process is required to serve public pages. Leptos emits only two empty SSR resource-state markers; the validator rejects external scripts or any non-empty application script, and the response CSP blocks script execution.
- Cloudflare Pages serves the generated site, with response headers and redirects in static/.
- Product applications remain in their own repositories and deployments. This site is the organizational front door, not a replacement runtime for Symthaea, Mycelix, Sol Atlas, Pulse, Praxis or Xenia.

## Pages

| Route | Purpose |
|---|---|
| / | Organization and research portfolio overview |
| /projects/ | Project index with explicit maturity descriptions and links to deep dives |
| /projects/{symthaea,mycelix,symtropy,sol-atlas,xenia,luminous-platform}/ | Individual project architecture, evidence, limitations and benchmark plans |
| /benchmarks/ | Portfolio-wide paradigm shifts, industry comparators and proposed acceptance criteria |
| /research/ | Evidence and reproducibility standards |
| /funding/ | Research programmes and funding priorities |
| /principles/ | Structural Love and the Eight Harmonies |
| /library/ | Curated archive of philosophical and historical content |
| /about/ | Organization, principles and accountability |
| /404.html | Static not-found page |

## Local build

Requirements: Rust stable, Cargo and Python 3.

    cargo fmt --all -- --check
    cargo run --release
    python3 scripts/check_site.py dist

The generated website is in dist/. Open dist/index.html in a browser or serve it with any static file server.

## Cloudflare Pages

The repository default branch is master. The build is run by GitHub Actions and the generated dist/ directory is published with Wrangler.

Create a Cloudflare Pages project named luminousdynamics-io in the Cloudflare account that owns luminousdynamics.io. Add the GitHub Actions repository secrets CLOUDFLARE_API_TOKEN and CLOUDFLARE_ACCOUNT_ID. See docs/CLOUDFLARE_DEPLOYMENT.md for safe preview, custom-domain and DNS cutover steps.

A Cloudflare deployment is not considered complete until the Pages custom domain is attached in the dashboard and HTTPS has been verified. Do not change apex DNS before the Pages deployment is live.

## Domain migration

luminousdynamics.io is the only canonical domain currently confirmed as owned by Luminous Dynamics. Former domains are treated as unowned and are not used for redirects, email, canonical URLs, application origins or trust anchors. See docs/DOMAIN_MIGRATION.md for the content map and application cutover checklist.

## Evidence and maturity

The website distinguishes active engineering, experimental research, pre-alpha software, proposed work and historical projects. Test counts and benchmark claims belong in project-specific evidence records with exact revisions and reproduction instructions—not as free-floating marketing statistics.

The current project repository README, status files, security notes and CI results are the source of truth for each project's implementation and maturity. Each project deep dive pins the source revision used for its editorial snapshot and labels benchmark goals as proposed rather than achieved. See docs/LEPTOS_ARCHITECTURE.md for the inventory of existing ecosystem Leptos applications and the boundaries between the organization site and product runtimes. The full benchmark strategy is in docs/BENCHMARKS_AND_PARADIGM_SHIFTS.md; reusable experimental receipts are specified in docs/RESEARCH_ARTIFACT_TEMPLATE.md and validated against docs/schemas/research-artifact.schema.json; see docs/RESEARCH_SCHEMA_GUIDE.md for how to interpret and validate records without overstating what schema validation proves.

## Licensing

The previous README claimed an MIT license, but the repository did not contain a corresponding LICENSE file. No new license is asserted by this migration. Confirm the intended license for site source and content before accepting external contributions or inviting reuse.
