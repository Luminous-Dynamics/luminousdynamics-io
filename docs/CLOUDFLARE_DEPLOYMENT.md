# Cloudflare Pages deployment

## Architecture

- GitHub repository: Luminous-Dynamics/luminousdynamics-io
- Source branch: master
- Build: Rust stable + Leptos 0.8 + leptos_static
- Output: dist/
- CDN/static hosting: Cloudflare Pages
- Custom domain: luminousdynamics.io

No JavaScript package manager, database, API server or long-lived Rust process is needed to serve the organization's public pages. Wrangler is used only as a deployment client by CI.

## One-time Cloudflare setup

1. In the Cloudflare account that manages luminousdynamics.io, create a Pages project named luminousdynamics-io.
2. Do not attach the apex domain yet. First deploy a preview or production build to the Pages-provided pages.dev hostname and test it.
3. Create a Cloudflare API token scoped to the correct account and Pages project deployment permissions. Do not use a Global API Key.
4. Add these GitHub Actions repository secrets:
   - CLOUDFLARE_API_TOKEN
   - CLOUDFLARE_ACCOUNT_ID
5. Run the GitHub Actions deployment from the intended production branch.
6. In Cloudflare Pages, attach luminousdynamics.io as a custom domain.
7. Confirm Cloudflare has provisioned HTTPS and the root page is served from the Pages project before changing the production DNS route.
8. Only after that verification, retire the old GitHub Pages custom-domain binding and remove the repository CNAME file if it is no longer required.
9. Set www.luminousdynamics.io as an optional alias only after adding and validating its DNS record; it is not assumed to exist.

Cloudflare Pages custom domains require the domain to be added in Pages. A DNS CNAME by itself is not sufficient to establish the Pages custom-domain association. For an apex domain, the domain must be an active zone managed by the same Cloudflare account.

## GitHub Actions deployment

The .github/workflows/cloudflare-pages.yml workflow builds the static site and uses Wrangler to publish the dist/ directory. If the Cloudflare secrets are absent, the workflow should clearly skip the deploy step rather than fail the build or pretend that a deployment happened.

## Deployment verification checklist

- /, /projects/, /research/, /benchmarks/, /funding/, /principles/, /library/ and /about/ each return 200.
- /projects/symthaea/, /projects/mycelix/, /projects/symtropy/, /projects/sol-atlas/, /projects/xenia/ and /projects/luminous-platform/ each return 200.
- /404.html returns the branded not-found page with an actual 404 response at the edge.
- Every page has a unique title, description, Open Graph URL and canonical URL on https://luminousdynamics.io.
- /robots.txt and /sitemap.xml are valid and refer only to the canonical .io host.
- No first-party page links to an unowned historical domain.
- No third-party script, font or CDN is required for normal navigation; verify the restrictive CSP and absence of executable first-party JavaScript.
- The build has passed the project-registry tests and machine-readable research-schema validator; the generated-site validator confirms route/sitemap parity, metadata, accessibility structure and raw HTML/CSS size budgets.
- Run Lighthouse CI or equivalent lab diagnostics after preview deployment, then measure field Core Web Vitals at the 75th percentile after real traffic exists. The proposed goals are LCP <=2.5s, INP <=200ms and CLS <=0.1; do not describe lab scores or synthetic tests as field results.
- Complete manual keyboard, zoom/reflow and screen-reader checks; automated accessibility checks are not by themselves WCAG conformance evidence.
- _headers is active and security headers are present in the production response.
- The site is usable with keyboard navigation, reduced motion and a narrow mobile viewport.
- Cloudflare analytics, uptime checks and error logs are checked after cutover; establish an operational availability SLO only after sufficient observations exist.

## Rollback

Keep the current production site and current DNS configuration unchanged until the Pages preview has passed the route and asset checks. Record the previous DNS values before cutover. If the Pages build or custom domain fails, restore the previous DNS route and diagnose the deployment; do not create redirects through a former unowned domain.
