#!/usr/bin/env python3
"""Static site generator for the Variance GitHub Pages site.

Zero third-party dependencies (Python 3.11+ standard library only). Reads project
metadata from Cargo.toml, CITATION.cff, validation/REPORT.md, validation/PYTHON_REPORT.md,
and the bilingual chapters in docs/guide/{en,fr}/ (listed in CHAPTER_FILES, site/content.py).

Usage:
    python site/build.py
    python site/build.py --base-url https://maximedeprince.github.io/variance --check
    python site/build.py --release-version 0.3.0   # download links of a published release
    python site/build.py --app target/web   # with the version for the browser, under app/
                                            # (built by crates/variance/web/build.sh)
"""

from __future__ import annotations

import argparse
import dataclasses
import html.parser
import json
import re
import shutil
import sys
from pathlib import Path
from urllib.parse import urlparse

SITE_DIR = Path(__file__).resolve().parent
REPO_ROOT = SITE_DIR.parent
sys.path.insert(0, str(SITE_DIR))

from content import (  # noqa: E402
    CHAPTER_FILES,
    chapter_part,
    extract_index_summaries,
    load_project_meta,
)
from md import render_guide_markdown  # noqa: E402
from render import (  # noqa: E402
    ChapterInfo,
    lang_prefix,
    page_rel_href,
    render_404,
    render_download,
    render_guide_chapter,
    render_guide_home,
    render_home,
    render_linux,
    render_prism,
    render_validation,
)

DEFAULT_BASE_URL = "https://maximedeprince.github.io/variance"

# The version for the browser, as crates/variance/web/build.sh leaves it in target/web.
APP_FILES = ["index.html", "variance.js", "variance.png", "variance_bg.wasm"]
# Written next to them by cargo-about (pages.yml); a local build can do without.
APP_LICENSES = "THIRD-PARTY-LICENSES.html"

SITE_IMAGES = [
    "apercu.png",
    "theme-sombre.png",
    "demo.gif",
    "table-donnees.png",
    "resultats-anova.png",
    "regression-parametres.png",
    "regression-resultats.png",
    "types-de-graphes.png",
    "graphe-dose-reponse.png",
    "graphe-comparaisons.png",
    "graphe-survie.png",
    "graphe-bulles.png",
    "graphe-barres-erreurs.png",
    "graphe-anneau.png",
]


def check_chapter_list(lang: str) -> None:
    """Stops the build when the guide folder and CHAPTER_FILES disagree, so that no chapter is
    left off the site without anyone noticing."""
    guide_dir = REPO_ROOT / "docs" / "guide" / lang
    on_disk = {path.stem for path in guide_dir.glob("*.md")}
    listed = set(CHAPTER_FILES)
    problems = [f"docs/guide/{lang}/{stem}.md does not exist" for stem in sorted(listed - on_disk)]
    problems += [
        f"docs/guide/{lang}/{stem}.md is not listed in CHAPTER_FILES (site/content.py)"
        for stem in sorted(on_disk - listed)
    ]
    if problems:
        raise SystemExit("The guide chapters and the site disagree:\n  " + "\n  ".join(problems))


def load_chapters(lang: str) -> list[ChapterInfo]:
    check_chapter_list(lang)
    guide_dir = REPO_ROOT / "docs" / "guide" / lang
    index_text = (guide_dir / "00-index.md").read_text(encoding="utf-8")
    summaries = extract_index_summaries(index_text)

    lp = lang_prefix(lang)
    chapters: list[ChapterInfo] = []
    part_counters = {0: 0, 1: 0, 2: 0}
    summary_idx = 0

    for stem in CHAPTER_FILES:
        md_text = (guide_dir / f"{stem}.md").read_text(encoding="utf-8")
        part = chapter_part(stem)
        is_home = part == 0
        if is_home:
            num = 0
            summary = ""
            cur_dir = "guide" if lang == "en" else "fr/guide"
        else:
            part_counters[part] += 1
            num = part_counters[part]
            summary = summaries[summary_idx] if summary_idx < len(summaries) else ""
            summary_idx += 1
            cur_dir = f"guide/{stem}" if lang == "en" else f"fr/guide/{stem}"

        def make_url(target_stem: str, _cur: str = cur_dir) -> str:
            if target_stem == "00-index":
                return page_rel_href(_cur, f"{lp}guide/")
            return page_rel_href(_cur, f"{lp}guide/{target_stem}/")

        rendered = render_guide_markdown(
            md_text,
            chapter_url_fn=make_url,
            skip_h1=True,
            skip_contents_section=is_home,
        )
        minutes = max(1, round(rendered.word_count / 200.0))
        chapters.append(
            ChapterInfo(
                file=stem,
                part=part,
                number=num,
                title=rendered.title,
                minutes=minutes,
                summary=summary,
                rendered=rendered,
            )
        )
    return chapters


def build_search_index(chapters: list[ChapterInfo]) -> list[dict]:
    entries: list[dict] = []
    for ch in chapters:
        if ch.part == 0:
            continue
        sections = []
        for sn in ch.rendered.snippets:
            text = " ".join(sn.text.split())
            if text:
                sections.append({"h": sn.section_title, "a": sn.section_slug, "x": text})
        entries.append(
            {
                "f": ch.file,
                "n": f"{ch.number:02d}",
                "t": ch.title,
                "s": sections,
            }
        )
    return entries


def write_text(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8", newline="\n")


def build_site(
    out_dir: Path,
    base_url: str,
    release_version: str | None = None,
    app_dir: Path | None = None,
) -> list[str]:
    base_url = base_url.rstrip("/")
    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    meta = load_project_meta(REPO_ROOT)
    if release_version:
        # The download links name the files of this release: Cargo.toml already carries the
        # next version between the merge of a release pull request and its publication.
        meta = dataclasses.replace(meta, version=release_version)

    # Copy static assets
    assets_out = out_dir / "assets"
    assets_out.mkdir(parents=True, exist_ok=True)
    shutil.copy2(SITE_DIR / "assets" / "style.css", assets_out / "style.css")
    shutil.copy2(SITE_DIR / "assets" / "app.js", assets_out / "app.js")
    shutil.copy2(REPO_ROOT / "crates" / "variance" / "assets" / "variance.png", assets_out / "variance.png")

    img_out = out_dir / "img"
    img_out.mkdir(parents=True, exist_ok=True)
    img_src_dir = REPO_ROOT / "docs" / "images" / "readme"
    for img_name in SITE_IMAGES:
        src = img_src_dir / img_name
        if not src.exists():
            raise FileNotFoundError(f"Missing screenshot: {src}")
        shutil.copy2(src, img_out / img_name)

    sitemap_urls: list[str] = []

    if app_dir is not None:
        missing = [name for name in APP_FILES if not (app_dir / name).is_file()]
        if missing:
            raise SystemExit(f"{app_dir}: not a build of the browser version ({missing} missing)")
        (out_dir / "app").mkdir()
        for name in APP_FILES:
            shutil.copy2(app_dir / name, out_dir / "app" / name)
        if (app_dir / APP_LICENSES).is_file():
            shutil.copy2(app_dir / APP_LICENSES, out_dir / "app" / APP_LICENSES)
        else:
            print(f"Warning: {app_dir} has no {APP_LICENSES}, which a published site needs.")

    def emit(rel_dir: str, html_str: str) -> None:
        clean = rel_dir.strip("/")
        target = out_dir / clean / "index.html" if clean else out_dir / "index.html"
        write_text(target, html_str)
        url_path = f"/{clean}/" if clean else "/"
        sitemap_urls.append(f"{base_url}{url_path}")

    for lang in ("en", "fr"):
        lp = lang_prefix(lang)
        chapters = load_chapters(lang)

        emit(lp.rstrip("/"), render_home(lang, meta, base_url))
        emit(f"{lp}download", render_download(lang, meta, base_url))
        emit(f"{lp}validation", render_validation(lang, meta, base_url))
        emit(f"{lp}prism", render_prism(lang, meta, base_url))
        emit(f"{lp}linux", render_linux(lang, meta, base_url))
        emit(f"{lp}guide", render_guide_home(lang, chapters, meta, base_url))

        for idx, ch in enumerate(chapters):
            if ch.part == 0:
                continue
            emit(f"{lp}guide/{ch.file}", render_guide_chapter(lang, chapters, idx, meta, base_url))

        search_data = build_search_index(chapters)
        write_text(
            assets_out / f"guide-index-{lang}.json",
            json.dumps(search_data, ensure_ascii=False, separators=(",", ":")),
        )

    if app_dir is not None:
        sitemap_urls.append(f"{base_url}/app/")

    write_text(out_dir / "404.html", render_404(meta, base_url))
    write_text(out_dir / ".nojekyll", "")

    sitemap_xml = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
        + "".join(f"  <url><loc>{u}</loc></url>\n" for u in sitemap_urls)
        + "</urlset>\n"
    )
    write_text(out_dir / "sitemap.xml", sitemap_xml)
    write_text(
        out_dir / "robots.txt",
        f"User-agent: *\nAllow: /\n\nSitemap: {base_url}/sitemap.xml\n",
    )
    return sitemap_urls


class _LinkCollector(html.parser.HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.refs: list[tuple[str, str]] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attr_map = dict(attrs)
        if tag in ("a", "link") and attr_map.get("href"):
            self.refs.append((tag, attr_map["href"]))
        if tag in ("img", "script") and attr_map.get("src"):
            self.refs.append((tag, attr_map["src"]))


def verify_site(out_dir: Path, base_url: str, with_app: bool) -> list[str]:
    """Checks that every local href/src across all generated HTML pages resolves cleanly (the
    links to the version for the browser only when it was put in the site)."""
    errors: list[str] = []
    base_path = urlparse(base_url).path.rstrip("/") + "/"

    chapter_count = sum(1 for stem in CHAPTER_FILES if chapter_part(stem) != 0)
    # In each language: home, download, validation, Prism, Linux and the guide home, then one
    # page per chapter; and the 404 page.
    expected_pages = 2 * (6 + chapter_count) + 1
    html_files = sorted(out_dir.rglob("*.html"))
    if len(html_files) < expected_pages:
        errors.append(f"Expected >= {expected_pages} HTML pages, found {len(html_files)}")

    for html_path in html_files:
        collector = _LinkCollector()
        collector.feed(html_path.read_text(encoding="utf-8"))
        for tag, ref in collector.refs:
            if ref.startswith(("http://", "https://", "mailto:", "#", "data:")):
                continue
            clean_ref = ref.split("#", 1)[0].split("?", 1)[0]
            if not clean_ref:
                continue
            if clean_ref.startswith(base_path):
                target = out_dir / clean_ref[len(base_path) :]
            elif clean_ref.startswith("/"):
                target = out_dir / clean_ref.lstrip("/")
            else:
                target = (html_path.parent / clean_ref).resolve()
            if target.is_dir():
                target = target / "index.html"
            if not with_app and target.resolve() == (out_dir / "app").resolve():
                continue
            if not target.exists():
                rel = html_path.relative_to(out_dir)
                errors.append(f"{rel}: broken <{tag}> reference '{ref}' -> {target}")

    for lang in ("en", "fr"):
        idx_file = out_dir / "assets" / f"guide-index-{lang}.json"
        data = json.loads(idx_file.read_text(encoding="utf-8"))
        if len(data) != chapter_count:
            errors.append(f"guide-index-{lang}.json expected {chapter_count} chapters, found {len(data)}")

    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description="Build the Variance GitHub Pages site.")
    parser.add_argument("--base-url", default=DEFAULT_BASE_URL, help="Canonical site base URL")
    parser.add_argument("--out", default=str(SITE_DIR / "_site"), help="Output directory")
    parser.add_argument("--check", action="store_true", help="Verify all local links and assets")
    parser.add_argument(
        "--release-version",
        help="Version of the latest published release, for the download links and the version "
        "shown (default: the version in Cargo.toml)",
    )
    parser.add_argument(
        "--app",
        type=Path,
        help="Folder of the version for the browser (target/web), published under app/. Without "
        "it, the links to app/ are not checked",
    )
    args = parser.parse_args()

    release_version = args.release_version.removeprefix("v") if args.release_version else None
    if release_version and not re.fullmatch(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?", release_version):
        parser.error(f"--release-version: not a version number: {args.release_version!r}")

    out_dir = Path(args.out).resolve()
    urls = build_site(out_dir, args.base_url, release_version, args.app)
    print(f"Built {len(urls)} pages + 404 + search indices into {out_dir}")

    if args.check:
        errors = verify_site(out_dir, args.base_url, with_app=args.app is not None)
        if errors:
            for err in errors:
                print(f"ERROR: {err}", file=sys.stderr)
            return 1
        print("Integrity check passed: 0 broken local links or missing assets.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
