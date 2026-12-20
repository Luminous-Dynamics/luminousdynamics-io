#!/usr/bin/env python3
"""Validate generated Leptos pages before Cloudflare Pages deployment."""

from __future__ import annotations

import argparse
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlparse
import sys


ROUTES = {
    "/": "index.html",
    "/projects/": "projects/index.html",
    "/research/": "research/index.html",
    "/funding/": "funding/index.html",
    "/principles/": "principles/index.html",
    "/library/": "library/index.html",
    "/about/": "about/index.html",
    "/404.html": "404.html",
}

OLD_DOMAINS = (
    "luminousdynamics.org",
    "relationalharmonics.org",
    "nixforhumanity.org",
    "mycelix.net",
    "evolvingresonantcocreationism.com",
    "infin.love",
    "terra-lumina.com",
    "terra.luminousdynamics.org",
    "docs.luminousdynamics.org",
    "install.nixforhumanity.org",
)


class PageParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.title_depth = 0
        self.title_parts: list[str] = []
        self.description = ""
        self.canonicals: list[str] = []
        self.og_urls: list[str] = []
        self.links: list[str] = []
        self.scripts: list[tuple[dict[str, str], str]] = []
        self._in_script = False
        self._script_attrs: dict[str, str] = {}
        self._script_body = ""

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attrs_map = {key.lower(): value or "" for key, value in attrs}
        if tag == "title":
            self.title_depth += 1
        elif tag == "meta":
            if attrs_map.get("name", "").lower() == "description":
                self.description = attrs_map.get("content", "")
            if attrs_map.get("property", "").lower() == "og:url":
                self.og_urls.append(attrs_map.get("content", ""))
        elif tag == "link":
            if attrs_map.get("rel", "").lower() == "canonical":
                self.canonicals.append(attrs_map.get("href", ""))
            href = attrs_map.get("href", "")
            if href:
                self.links.append(href)
        elif tag == "script":
            self._in_script = True
            self._script_attrs = attrs_map
            self._script_body = ""
        elif tag == "a":
            href = attrs_map.get("href", "")
            if href:
                self.links.append(href)

    def handle_endtag(self, tag: str) -> None:
        if tag == "title" and self.title_depth:
            self.title_depth -= 1
        elif tag == "script" and self._in_script:
            self.scripts.append((self._script_attrs, self._script_body.strip()))
            self._in_script = False
            self._script_attrs = {}
            self._script_body = ""

    def handle_data(self, data: str) -> None:
        if self.title_depth:
            self.title_parts.append(data)
        if self._in_script:
            self._script_body += data


def route_target(output: Path, href: str) -> Path | None:
    parsed = urlparse(href)
    if parsed.scheme or parsed.netloc or not parsed.path.startswith("/"):
        return None
    path = parsed.path
    if path == "/":
        return output / "index.html"
    candidate = output / path.lstrip("/")
    if path.endswith("/"):
        candidate = candidate / "index.html"
    elif not candidate.suffix:
        candidate = candidate / "index.html"
    return candidate


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("output", nargs="?", default="dist", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()

    if not output.is_dir():
        print(f"FAIL: output directory not found: {output}")
        return 1

    failures: list[str] = []

    for route, relative in ROUTES.items():
        target = output / relative
        if not target.is_file():
            failures.append(f"missing generated route: {route} -> {relative}")

    for relative in ("styles.css", "favicon.svg", "robots.txt", "sitemap.xml", "_headers", "_redirects"):
        if not (output / relative).is_file():
            failures.append(f"missing static asset: {relative}")

    html_files = sorted(output.rglob("*.html"))
    if not html_files:
        failures.append("no HTML pages were generated")

    for page in html_files:
        text = page.read_text(encoding="utf-8")
        lower_text = text.lower()
        rel = page.relative_to(output).as_posix()

        for old_domain in OLD_DOMAINS:
            if old_domain in lower_text:
                failures.append(f"{rel}: references former domain {old_domain}")

        if rel == "404.html":
            continue

        parsed = PageParser()
        parsed.feed(text)
        allowed_leptos_markers = {
            "__RESOLVED_RESOURCES=[];__SERIALIZED_ERRORS=[];__PENDING_RESOURCES=[];__RESOURCE_RESOLVERS=[];",
            "__INCOMPLETE_CHUNKS=[];",
        }
        for script_attrs, script_body in parsed.scripts:
            if script_attrs.get("src") or script_body not in allowed_leptos_markers:
                failures.append(f"{rel}: unexpected or non-empty script element: attrs={script_attrs}, body={script_body[:120]!r}")
        title = " ".join(parsed.title_parts).strip()
        if not title:
            failures.append(f"{rel}: missing page title")
        if not parsed.description.strip():
            failures.append(f"{rel}: missing meta description")
        if len(parsed.canonicals) != 1:
            failures.append(f"{rel}: expected exactly one canonical URL, found {len(parsed.canonicals)}")
        else:
            canonical = urlparse(parsed.canonicals[0])
            if canonical.scheme != "https" or canonical.netloc != "luminousdynamics.io":
                failures.append(f"{rel}: canonical URL is not on the owned .io domain")
        if len(parsed.og_urls) != 1:
            failures.append(f"{rel}: expected exactly one Open Graph URL, found {len(parsed.og_urls)}")
        else:
            og_url = urlparse(parsed.og_urls[0])
            if og_url.scheme != "https" or og_url.netloc != "luminousdynamics.io":
                failures.append(f"{rel}: Open Graph URL is not on the owned .io domain")

        for href in parsed.links:
            target = route_target(output, href)
            if target is not None and not target.is_file():
                failures.append(f"{rel}: broken internal link {href} (expected {target.relative_to(output)})")

    sitemap = (output / "sitemap.xml").read_text(encoding="utf-8") if (output / "sitemap.xml").is_file() else ""
    if "https://luminousdynamics.io/" not in sitemap:
        failures.append("sitemap does not declare the canonical .io root")
    for old_domain in OLD_DOMAINS:
        if old_domain in sitemap.lower():
            failures.append(f"sitemap references former domain {old_domain}")

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}")
        print(f"\n{len(failures)} site validation failure(s).")
        return 1

    print(f"PASS: validated {len(html_files)} HTML page(s) in {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
