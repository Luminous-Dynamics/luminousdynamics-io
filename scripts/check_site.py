#!/usr/bin/env python3
"""Validate generated Leptos pages before Cloudflare Pages deployment."""

from __future__ import annotations

import argparse
from datetime import date
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlparse
import xml.etree.ElementTree as ET
import sys


ROUTES = {
    "/": "index.html",
    "/projects/": "projects/index.html",
    "/research/": "research/index.html",
    "/benchmarks/": "benchmarks/index.html",
    "/projects/symthaea/": "projects/symthaea/index.html",
    "/projects/mycelix/": "projects/mycelix/index.html",
    "/projects/symtropy/": "projects/symtropy/index.html",
    "/projects/sol-atlas/": "projects/sol-atlas/index.html",
    "/projects/xenia/": "projects/xenia/index.html",
    "/projects/luminous-platform/": "projects/luminous-platform/index.html",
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
        self.html_lang = ""
        self.main_ids: list[str] = []
        self.h1_count = 0
        self.skip_links: list[str] = []
        self.images_missing_alt: list[str] = []
        self.blank_links_missing_noopener: list[str] = []
        self.ids_seen: set[str] = set()
        self.duplicate_ids: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attrs_map = {key.lower(): value or "" for key, value in attrs}
        element_id = attrs_map.get("id", "")
        if element_id:
            if element_id in self.ids_seen:
                self.duplicate_ids.append(element_id)
            self.ids_seen.add(element_id)
        if tag == "html":
            self.html_lang = attrs_map.get("lang", "")
        elif tag == "main":
            self.main_ids.append(element_id)
        elif tag == "h1":
            self.h1_count += 1
        elif tag == "img" and "alt" not in attrs_map:
            self.images_missing_alt.append(attrs_map.get("src", "<image without src>"))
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
            if href == "#main-content":
                self.skip_links.append(href)
            if attrs_map.get("target", "").lower() == "_blank":
                rel_tokens = set(attrs_map.get("rel", "").lower().split())
                if "noopener" not in rel_tokens:
                    self.blank_links_missing_noopener.append(href or "<anchor without href>")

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

    css_path = output / "styles.css"
    if css_path.is_file() and css_path.stat().st_size > 48 * 1024:
        failures.append(f"styles.css exceeds 48 KiB raw budget: {css_path.stat().st_size} bytes")

    headers_path = output / "_headers"
    if headers_path.is_file():
        headers_text = headers_path.read_text(encoding="utf-8")
        if "Content-Security-Policy:" not in headers_text or "script-src 'none'" not in headers_text:
            failures.append("_headers: restrictive CSP with script-src 'none' is required")

    html_files = sorted(output.rglob("*.html"))
    if not html_files:
        failures.append("no HTML pages were generated")

    page_titles: dict[str, str] = {}
    for page in html_files:
        text = page.read_text(encoding="utf-8")
        if page.stat().st_size > 80 * 1024:
            failures.append(f"{page.relative_to(output).as_posix()}: HTML exceeds 80 KiB raw budget")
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
        if parsed.html_lang.lower() != "en":
            failures.append(f"{rel}: expected <html lang=\"en\">")
        if len(parsed.main_ids) != 1 or parsed.main_ids[0] != "main-content":
            failures.append(f"{rel}: expected one main landmark with id=main-content")
        if parsed.h1_count != 1:
            failures.append(f"{rel}: expected exactly one primary h1, found {parsed.h1_count}")
        if not parsed.skip_links:
            failures.append(f"{rel}: missing skip link to #main-content")
        for image_src in parsed.images_missing_alt:
            failures.append(f"{rel}: image is missing an alt attribute: {image_src}")
        for href in parsed.blank_links_missing_noopener:
            failures.append(f"{rel}: target=\"_blank\" link lacks rel=\"noopener\": {href}")
        for duplicate_id in parsed.duplicate_ids:
            failures.append(f"{rel}: duplicate element id: {duplicate_id}")

        title = " ".join(parsed.title_parts).strip()
        if title and title in page_titles:
            failures.append(f"{rel}: duplicate page title also used by {page_titles[title]}")
        elif title:
            page_titles[title] = rel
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

    sitemap_path = output / "sitemap.xml"
    sitemap = sitemap_path.read_text(encoding="utf-8") if sitemap_path.is_file() else ""
    sitemap_urls: set[str] = set()
    if sitemap:
        try:
            sitemap_root = ET.fromstring(sitemap)
            namespace = "{http://www.sitemaps.org/schemas/sitemap/0.9}"
            sitemap_entries = sitemap_root.findall(f"{namespace}url")
            sitemap_urls = set()
            for entry in sitemap_entries:
                loc = entry.find(f"{namespace}loc")
                lastmod = entry.find(f"{namespace}lastmod")
                if loc is None or not loc.text or not loc.text.strip():
                    failures.append("sitemap contains a URL entry without a location")
                    continue
                url = loc.text.strip()
                if url in sitemap_urls:
                    failures.append(f"sitemap contains a duplicate URL: {url}")
                sitemap_urls.add(url)
                if lastmod is None or not lastmod.text:
                    failures.append(f"sitemap URL is missing lastmod: {url}")
                else:
                    try:
                        date.fromisoformat(lastmod.text.strip())
                    except ValueError:
                        failures.append(f"sitemap URL has an invalid lastmod date: {url}")
        except ET.ParseError as error:
            failures.append(f"sitemap.xml is not well-formed XML: {error}")
    if "https://luminousdynamics.io/" not in sitemap_urls:
        failures.append("sitemap does not declare the canonical .io root")
    expected_sitemap_urls = {
        f"https://luminousdynamics.io{route}"
        for route in ROUTES
        if route != "/404.html"
    }
    for sitemap_url in sorted(expected_sitemap_urls - sitemap_urls):
        failures.append(f"sitemap is missing generated route: {sitemap_url}")
    for sitemap_url in sorted(sitemap_urls - expected_sitemap_urls):
        failures.append(f"sitemap contains a URL without a generated page: {sitemap_url}")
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
