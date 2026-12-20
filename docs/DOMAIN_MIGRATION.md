# Domain migration and content preservation

## Canonical identity

The only domain currently confirmed as owned and controlled by Luminous Dynamics is:

- **https://luminousdynamics.io**

All other former domains must be treated as unowned and potentially controlled by unrelated parties. Do not use them as redirects, canonical URLs, email addresses, OAuth callbacks, CORS origins, cookie domains, service endpoints, DNS targets or trust anchors.

This applies even when an old domain appears in a public repository, old certificate, historic configuration, bookmark or search result.

## Preserve source; move the public address

The public GitHub organization remains the source of truth for code, papers, technical documentation and historical site material. This repository provides the human-readable organization entry point.

| Former public property | Preserved source | New canonical location / treatment |
|---|---|---|
| Luminous Dynamics .org site | luminousdynamics-org and organization profile | /, /projects/, /research/, /funding/, /about/ |
| Evolving Resonant Co-creationism | evolving-resonant-cocreationism | /principles/ and /library/; philosophical writing, not empirical evidence |
| Relational Harmonics | relationalharmonics | /principles/; original repository retained as history |
| Infin Love / Sacred Reciprocity | infin-love | /library/; archived concept, not a currently operating service |
| Luminous Nix website | nixforhumanity-org | /library/ as historical project; current Nix work is represented by Nixward and Nix Signature Policy |
| Mycelix web content | mycelix.net and mycelix repositories | Current status and technical source links from /projects/; current mycelix repo is authoritative |
| Terra Lumina / Terra Atlas vision and MVP | luminous-dynamics repository history and deprecated Terra Atlas MVP | /projects/ → Sol Atlas; historical concepts remain in Git |
| Former .org documentation links | Organization/project repository docs/ | GitHub documentation and /research/ where organization-wide standards belong |

The old repository history should not be rewritten merely to erase lost-domain strings. Historical context can be useful, and changing a string in a security or protocol file without reviewing its semantics can break real systems. Instead, current public-facing entry points must stop linking to unowned domains.

## Application hostname migration

A website content migration is not the same as moving a running application. Do not create vanity DNS records for an application until the application is deployed and its backend, authentication, TLS, WebSocket, callback and origin configuration has been migrated and tested.

The following are candidate .io hostnames, not claims that DNS or services are already configured:

| Application / service | Candidate .io hostname | Required verification before DNS cutover |
|---|---|---|
| Mycelix project portal | mycelix.luminousdynamics.io or /projects/ | Decide whether the portal is a static project site or an application; do not create a nonfunctional hostname merely for symmetry |
| Pulse | mail.luminousdynamics.io | Verify mail UI, conductor WebSocket, token gate, cookie scope, CSP, OAuth/callbacks and all API origins |
| Praxis | praxis.luminousdynamics.io | Verify source build, static asset base paths, authentication, PWA/service-worker scope and Holochain endpoints |
| Sensorium | sensorium.luminousdynamics.io | Verify live build, API and conductor connectivity, identity model, TLS and data migration |
| Prism | prism.luminousdynamics.io | Verify the app, proxy, routing and access controls |
| Nix installer | install.luminousdynamics.io | Verify the actual installer artifact, boot scripts, download integrity and recovery path before publishing installation commands |
| Documentation | docs.luminousdynamics.io | Optional; GitHub remains canonical until a maintained docs build exists |

Existing .io application hosts such as symthaea.luminousdynamics.io and atlas.luminousdynamics.io can remain separate from the organizational root website, subject to checking their DNS and service health. They must not become runtime dependencies of the root site.

## Security and identity cleanup

Before any hostname cutover, inspect the relevant repository and service configuration for:

- CORS allowlists, Origin comparisons and Referer checks.
- OAuth and OIDC redirect/callback URIs.
- Cookie Domain and SameSite attributes.
- Content-Security-Policy connect-src, frame-src, form-action and img-src.
- WebSocket, WebTransport, IPFS gateway and API URLs.
- Holochain conductor URLs and bootstrap addresses.
- Installer URLs, package metadata, signed manifests and update channels.
- Email addresses, security contacts, issue templates and disclosure policies.
- robots.txt, sitemap, Open Graph metadata and canonical links.

Do not replace every historical domain match with .io in one mass edit. Classify each match as a current public link, live runtime origin, installer/protocol endpoint, historical reference or stale documentation. Make changes in the repository that owns the actual service, then test the end-to-end path.

## Current site safeguards

The new organizational site:

- Uses only luminousdynamics.io for canonical URLs and the sitemap.
- Uses GitHub links as the durable source for project code and historical site records.
- Does not send visitors to former domains.
- Does not claim that old applications or domains have been migrated just because their source code is available.
- Keeps technical maturity and security disclosures visible.

## Cutover sequence

1. Deploy the Leptos build to a Cloudflare Pages preview URL.
2. Test every route, canonical URL, static asset, 404 response, mobile layout and security header.
3. Create the Cloudflare Pages production project and attach luminousdynamics.io while the current site remains available.
4. Confirm the Pages deployment is successful and Cloudflare has issued a valid certificate.
5. Coordinate the apex DNS cutover inside the account that controls luminousdynamics.io.
6. Disable the old GitHub Pages custom-domain deployment after Cloudflare is serving the site.
7. Recheck DNS, HTTPS, sitemap, redirects and search indexing.
8. Migrate each project application independently with a written origin/callback cutover checklist.

**Important:** this repository branch is a prepared migration, not a statement that Cloudflare DNS, Pages or the production domain has already been changed. No domain cutover is performed by this repository commit.
