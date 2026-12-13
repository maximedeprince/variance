"""HTML renderers for all Variance website pages (EN and FR)."""

from __future__ import annotations

import html
import json
import re
from dataclasses import dataclass
from urllib.parse import urlparse

from content import (
    CHECK_OUTPUT_SAMPLE,
    CHECK_PY_SAMPLE,
    CHECK_R_SAMPLE,
    CLI_SAMPLE,
    JOURNAL_PRESETS,
    LATEST_RELEASE_URL,
    REPO_URL,
    STRINGS,
    ProjectMeta,
    fmt_num,
    release_asset_url,
)
from md import RenderedMarkdown

ICON_SUN = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" '
    'stroke-linecap="round" stroke-linejoin="round" class="theme-icon-sun" aria-hidden="true">'
    '<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41'
    'M2 12h2m16 0h2M4.93 19.07l1.41-1.41m11.32-11.32 1.41-1.41"/></svg>'
)
ICON_MOON = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" '
    'stroke-linecap="round" stroke-linejoin="round" class="theme-icon-moon" aria-hidden="true">'
    '<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>'
)
ICON_GITHUB = (
    '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">'
    '<path d="M12 .5a12 12 0 0 0-3.79 23.39c.6.11.82-.26.82-.58v-2.04c-3.34.73-4.04-1.61-4.04-1.61'
    '-.55-1.38-1.33-1.75-1.33-1.75-1.09-.74.08-.73.08-.73 1.2.08 1.84 1.23 1.84 1.23 1.07 1.83 '
    '2.81 1.3 3.49 1 .11-.78.42-1.3.76-1.6-2.67-.3-5.47-1.33-5.47-5.93 0-1.31.47-2.38 1.24-3.22'
    '-.12-.3-.54-1.52.12-3.18 0 0 1.01-.32 3.3 1.23a11.5 11.5 0 0 1 6.02 0c2.29-1.55 3.3-1.23 '
    '3.3-1.23.66 1.66.24 2.88.12 3.18.77.84 1.24 1.91 1.24 3.22 0 4.61-2.81 5.62-5.49 5.92.43.37'
    '.82 1.1.82 2.22v3.29c0 .32.22.7.82.58A12 12 0 0 0 12 .5Z"/></svg>'
)
ICON_MENU = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" '
    'stroke-linecap="round" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>'
)
ICON_DOWNLOAD = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" '
    'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">'
    '<path d="M12 3v12m0 0-4.5-4.5M12 15l4.5-4.5M4 20h16"/></svg>'
)
ICON_PLAY = (
    '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">'
    '<path d="M8 5.4v13.2c0 .9 1 1.4 1.7.9l9.6-6.6c.6-.4.6-1.4 0-1.8L9.7 4.5C9 4 8 4.5 8 5.4z"/></svg>'
)
ICON_CHECK = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" '
    'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">'
    '<path d="m5 12.5 4.5 4.5L19 7.5"/></svg>'
)
ICON_PLUS = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" '
    'stroke-linecap="round" aria-hidden="true"><path d="M12 5.5v13M5.5 12h13"/></svg>'
)
ICON_SEARCH = (
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" '
    'stroke-linecap="round" stroke-linejoin="round" class="guide-search-icon" aria-hidden="true">'
    '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>'
)

# Light mode by default; only enables dark mode if the visitor explicitly switched to it.
THEME_BOOTSTRAP = (
    "<script>(function(){try{if(localStorage.getItem('variance-theme')==='dark')"
    "document.documentElement.setAttribute('data-theme','dark');}catch(e){}})();</script>"
)


@dataclass
class ChapterInfo:
    file: str
    part: int
    number: int
    title: str
    minutes: int
    summary: str
    rendered: RenderedMarkdown


def esc(text: str) -> str:
    return html.escape(text, quote=True)


def root_prefix(rel_dir: str) -> str:
    clean = rel_dir.strip("/")
    if not clean:
        return ""
    return "../" * (clean.count("/") + 1)


def lang_prefix(lang: str) -> str:
    return "" if lang == "en" else "fr/"


def page_rel_href(cur_dir: str, target_rel: str) -> str:
    p = root_prefix(cur_dir)
    if not target_rel or target_rel == "/":
        return p or "./"
    return f"{p}{target_rel.lstrip('/')}"


def app_href(rel_dir: str, lang: str, demo: bool = True) -> str:
    """Link to the version for the browser (published under app/), in the language of the page:
    on the demonstration project, or empty for a visitor with a file to open. app.js adds the
    dark theme when the site is in it (links with data-app-link)."""
    query = f"demo&lang={lang}" if demo else f"lang={lang}"
    return f"{page_rel_href(rel_dir, 'app/')}?{query}"


def _try_strip(lang: str, rel_dir: str, text_key: str, demo: bool = True) -> str:
    """One-line invitation to the version for the browser, on the other pages of the site."""
    t = STRINGS[lang]["try"]
    return (
        f'<div class="try-strip"><p>{esc(t[text_key])}</p>'
        f'<a class="btn btn-primary" href="{esc(app_href(rel_dir, lang, demo))}" data-app-link>'
        f"{ICON_PLAY}<span>{esc(t['cta'])}</span></a></div>"
    )


def highlight_code(raw: str, kind: str) -> str:
    lines_out: list[str] = []
    for line in raw.splitlines():
        e = html.escape(line, quote=False)
        if kind == "output":
            if e.rstrip().endswith(" yes"):
                e = e[:-3] + '<span class="tok-ok">yes</span>'
            elif e.startswith("R and Variance agree"):
                e = f'<span class="tok-ok">{e}</span>'
            elif e.startswith(" Quantity") or e.startswith("Comparison"):
                e = f'<span class="tok-kw">{e}</span>'
            lines_out.append(e)
            continue
        if line.lstrip().startswith("#"):
            lines_out.append(f'<span class="tok-comment">{e}</span>')
            continue
        e = re.sub(r'(&quot;|")([^"\n]*)("|&quot;)', r'<span class="tok-str">\1\2\3</span>', e)
        if kind == "r":
            e = re.sub(r"\b(function|for|in|if|else|return|TRUE|FALSE|NA)\b", r'<span class="tok-kw">\1</span>', e)
            e = e.replace("&lt;-", '<span class="tok-kw">&lt;-</span>')
        elif kind == "python":
            e = re.sub(r"\b(import|from|for|in|if|else|def|return|print)\b", r'<span class="tok-kw">\1</span>', e)
        elif kind == "cli":
            e = re.sub(r"\b(variance-cli)\b", r'<span class="tok-kw">\1</span>', e)
        lines_out.append(e)
    return "\n".join(lines_out)


def bibtex_block(meta: ProjectMeta) -> str:
    return (
        "@software{deprince_variance,\n"
        "  author    = {Deprince, Maxime},\n"
        "  title     = {Variance},\n"
        f"  version   = {{{meta.version}}},\n"
        "  publisher = {Zenodo},\n"
        f"  doi       = {{{meta.doi}}},\n"
        f"  url       = {{{meta.doi_url}}}\n"
        "}"
    )


def _download_cards_html(lang: str, meta: ProjectMeta, rel_dir: str) -> str:
    v = meta.version
    lp = lang_prefix(lang)
    badge = STRINGS[lang]["download_page"]["detected_badge"]

    win_exe = f"Variance-{v}-windows-x64.exe"
    win_zip = f"Variance-{v}-windows-x64.zip"
    mac_arm = f"Variance-{v}-macos-arm64.dmg"
    mac_x64 = f"Variance-{v}-macos-x64.dmg"
    lin_tgz = f"Variance-{v}-linux-x64.tar.gz"

    if lang == "fr":
        win_desc = "Exécutable autonome (zéro dépendance). L'archive .zip ajoute variance-cli.exe et les licences."
        mac_desc = "Contient Variance.app et variance-cli. Choisissez Apple Silicon (M1 à M4) ou Intel."
        mac_note = "Signature ad-hoc, sans notarisation Apple : macOS bloque le premier lancement. Ouvrez l'application une fois, puis cliquez sur « Ouvrir quand même » dans Réglages Système › Confidentialité et sécurité, ou lancez <code>xattr -dr com.apple.quarantine /Applications/Variance.app</code>."
        lin_desc = "Archive x64 incluant variance, variance-cli, l'icône, variance.desktop et install.sh."
        lin_note = "Décompressez puis lancez <code>./install.sh</code> pour installer dans <code>~/.local/bin</code>."
        btn_exe = f"Windows x64 (.exe)"
        btn_zip = "Archive portable + CLI (.zip)"
        btn_arm = "Apple Silicon (.dmg)"
        btn_x64 = "Intel x64 (.dmg)"
        btn_lin = "Linux x64 (.tar.gz)"
        btn_lin_more = "Guide d'installation Linux"
    else:
        win_desc = "Standalone binary (zero dependencies). The .zip archive also bundles variance-cli.exe and licenses."
        mac_desc = "Includes Variance.app and variance-cli. Pick Apple Silicon (M1 to M4) or Intel."
        mac_note = "Ad-hoc signed, not notarized by Apple: macOS blocks the first launch. Open the app once, then click Open Anyway in System Settings › Privacy &amp; Security, or run <code>xattr -dr com.apple.quarantine /Applications/Variance.app</code>."
        lin_desc = "x64 archive with variance, variance-cli, icon, variance.desktop, and install.sh."
        lin_note = "Extract the archive and run <code>./install.sh</code> to install into <code>~/.local/bin</code>."
        btn_exe = "Windows x64 (.exe)"
        btn_zip = "Portable bundle + CLI (.zip)"
        btn_arm = "Apple Silicon (.dmg)"
        btn_x64 = "Intel x64 (.dmg)"
        btn_lin = "Linux x64 (.tar.gz)"
        btn_lin_more = "Linux install guide"

    return f"""
    <div class="dl-grid">
      <div class="dl-card" data-os-card="windows">
        <div class="dl-card-head">
          <h3>Windows</h3>
          <span class="dl-badge">{esc(badge)}</span>
        </div>
        <p>{esc(win_desc)}</p>
        <div class="dl-links">
          <a class="btn btn-primary" href="{esc(release_asset_url(v, win_exe))}">{ICON_DOWNLOAD}<span>{esc(btn_exe)}</span></a>
          <a class="btn btn-secondary" href="{esc(release_asset_url(v, win_zip))}">{esc(btn_zip)}</a>
        </div>
        <div class="dl-note mono">Windows 10 / 11 (x86_64)</div>
      </div>

      <div class="dl-card" data-os-card="macos">
        <div class="dl-card-head">
          <h3>macOS</h3>
          <span class="dl-badge">{esc(badge)}</span>
        </div>
        <p>{esc(mac_desc)}</p>
        <div class="dl-links">
          <a class="btn btn-primary" href="{esc(release_asset_url(v, mac_arm))}">{ICON_DOWNLOAD}<span>{esc(btn_arm)}</span></a>
          <a class="btn btn-secondary" href="{esc(release_asset_url(v, mac_x64))}">{esc(btn_x64)}</a>
        </div>
        <div class="dl-note">{mac_note}</div>
      </div>

      <div class="dl-card" data-os-card="linux">
        <div class="dl-card-head">
          <h3>Linux</h3>
          <span class="dl-badge">{esc(badge)}</span>
        </div>
        <p>{esc(lin_desc)}</p>
        <div class="dl-links">
          <a class="btn btn-primary" href="{esc(release_asset_url(v, lin_tgz))}">{ICON_DOWNLOAD}<span>{esc(btn_lin)}</span></a>
          <a class="btn btn-secondary" href="{esc(page_rel_href(rel_dir, f'{lp}linux/'))}">{esc(btn_lin_more)}</a>
        </div>
        <div class="dl-note">{lin_note}</div>
      </div>
    </div>
    """


def render_shell(
    *,
    lang: str,
    rel_dir: str,
    active_nav: str,
    title: str,
    description: str,
    body_html: str,
    meta: ProjectMeta,
    base_url: str,
    en_rel_dir: str,
    fr_rel_dir: str,
    json_ld: dict | None = None,
    has_progress: bool = False,
    has_lightbox: bool = False,
) -> str:
    s = STRINGS[lang]
    nav = s["nav"]
    p = root_prefix(rel_dir)
    lp = lang_prefix(lang)

    canonical_path = f"/{rel_dir.strip('/')}/" if rel_dir.strip("/") else "/"
    canonical_url = f"{base_url.rstrip('/')}{canonical_path}"
    en_path = f"/{en_rel_dir.strip('/')}/" if en_rel_dir.strip("/") else "/"
    fr_path = f"/{fr_rel_dir.strip('/')}/" if fr_rel_dir.strip("/") else "/"
    en_url = f"{base_url.rstrip('/')}{en_path}"
    fr_url = f"{base_url.rstrip('/')}{fr_path}"
    og_image = f"{base_url.rstrip('/')}/img/apercu.png"

    # With its trailing slash, the link needs no redirect, and the 404 page makes it absolute.
    other_target = (fr_rel_dir if lang == "en" else en_rel_dir).strip("/")
    other_href = page_rel_href(rel_dir, f"{other_target}/" if other_target else "")

    nav_items = [
        ("home", nav["home"], lp),
        ("download", nav["download"], f"{lp}download/"),
        ("validation", nav["validation"], f"{lp}validation/"),
        ("prism", nav["prism"], f"{lp}prism/"),
        ("linux", nav["linux"], f"{lp}linux/"),
        ("guide", nav["guide"], f"{lp}guide/"),
    ]
    nav_links_html = "".join(
        f'<a href="{esc(page_rel_href(rel_dir, target))}"'
        + (' aria-current="page"' if key == active_nav else "")
        + f">{esc(label)}</a>"
        for key, label, target in nav_items
    )
    try_href = esc(app_href(rel_dir, lang))
    try_label = esc(s["try"]["nav"])

    if lang == "en":
        lang_switch_html = (
            '<span class="lang-active" aria-current="true">EN</span>'
            f'<a href="{esc(other_href)}" lang="fr" hreflang="fr" title="Version française">FR</a>'
        )
    else:
        lang_switch_html = (
            f'<a href="{esc(other_href)}" lang="en" hreflang="en" title="English version">EN</a>'
            '<span class="lang-active" aria-current="true">FR</span>'
        )

    ld_tag = ""
    if json_ld is not None:
        ld_tag = f'\n  <script type="application/ld+json">{json.dumps(json_ld, ensure_ascii=False)}</script>'

    progress_html = '<div class="reading-progress" aria-hidden="true"></div>' if has_progress else ""
    close_lbl = "Fermer (Échap)" if lang == "fr" else "Close (Esc)"
    lightbox_html = (
        '<div class="lightbox" id="lightbox" role="dialog" aria-modal="true" aria-hidden="true">'
        '<div class="lightbox-inner">'
        '<img src="" alt="">'
        '<div class="lightbox-bar"><span data-lb-caption></span>'
        f'<button type="button" class="lightbox-close" data-lb-close>{esc(close_lbl)}</button></div>'
        "</div></div>"
        if has_lightbox
        else ""
    )

    footer_cols = []
    for col_title, links in s["footer"]["cols"]:
        li_html = []
        for label, dest in links:
            if dest == "app":
                li_html.append(f'<li><a href="{try_href}" data-app-link>{esc(label)}</a></li>')
            elif dest.startswith("http"):
                li_html.append(f'<li><a href="{esc(dest)}" target="_blank" rel="noopener">{esc(label)}</a></li>')
            else:
                target = f"{lp}{dest.strip('/')}/"
                li_html.append(f'<li><a href="{esc(page_rel_href(rel_dir, target))}">{esc(label)}</a></li>')
        footer_cols.append(f'<div class="footer-col"><h3>{esc(col_title)}</h3><ul>{"".join(li_html)}</ul></div>')

    skip_label = "Aller au contenu" if lang == "fr" else "Skip to content"

    return f"""<!DOCTYPE html>
<html lang="{lang}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{esc(title)}</title>
  <meta name="description" content="{esc(description)}">
  <link rel="canonical" href="{esc(canonical_url)}">
  <link rel="alternate" hreflang="en" href="{esc(en_url)}">
  <link rel="alternate" hreflang="fr" href="{esc(fr_url)}">
  <link rel="alternate" hreflang="x-default" href="{esc(en_url)}">
  <meta property="og:type" content="website">
  <meta property="og:site_name" content="Variance">
  <meta property="og:title" content="{esc(title)}">
  <meta property="og:description" content="{esc(description)}">
  <meta property="og:url" content="{esc(canonical_url)}">
  <meta property="og:image" content="{esc(og_image)}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="{esc(title)}">
  <meta name="twitter:description" content="{esc(description)}">
  <meta name="twitter:image" content="{esc(og_image)}">
  <link rel="icon" type="image/png" href="{esc(p)}assets/variance.png">
  {THEME_BOOTSTRAP}
  <link rel="stylesheet" href="{esc(p)}assets/style.css">{ld_tag}
</head>
<body>
  <a class="skip-link" href="#main">{esc(skip_label)}</a>
  <header class="site-header">
    <div class="wrap header-inner">
      <a class="brand" href="{esc(page_rel_href(rel_dir, lp))}">
        <img src="{esc(p)}assets/variance.png" width="24" height="24" alt="">
        <span>Variance</span>
        <span class="brand-version">v{esc(meta.version)}</span>
      </a>
      <nav class="main-nav" aria-label="Main navigation">
        {nav_links_html}
        <a class="nav-try" href="{try_href}" data-app-link>{try_label}</a>
      </nav>
      <div class="header-actions">
        <a class="btn btn-primary header-try" href="{try_href}" data-app-link>{ICON_PLAY}<span>{try_label}</span></a>
        <div class="lang-switch" role="group" aria-label="Language">{lang_switch_html}</div>
        <button type="button" class="icon-btn" data-theme-toggle aria-label="{esc(s['theme_toggle'])}" title="{esc(s['theme_toggle'])}">
          {ICON_MOON}{ICON_SUN}
        </button>
        <a class="icon-btn" href="{esc(REPO_URL)}" target="_blank" rel="noopener" aria-label="GitHub" title="GitHub">
          {ICON_GITHUB}
        </a>
        <button type="button" class="icon-btn nav-toggle" data-nav-toggle aria-expanded="false" aria-label="{esc(s['menu_toggle'])}">
          {ICON_MENU}
        </button>
      </div>
    </div>
  </header>
  {progress_html}
  <main id="main">
    {body_html}
  </main>
  <footer class="site-footer">
    <div class="wrap">
      <div class="footer-grid">
        <div>
          <a class="brand" href="{esc(page_rel_href(rel_dir, lp))}">
            <img src="{esc(p)}assets/variance.png" width="22" height="22" alt="">
            <span>Variance</span>
          </a>
          <p style="margin:10px 0 0;max-width:34ch;">{esc(s['footer']['tagline'])}</p>
        </div>
        {"".join(footer_cols)}
      </div>
      <div class="footer-bottom">
        <span>© 2026 Variance contributors · GPL-3.0-or-later</span>
        <span class="mono">v{esc(meta.version)} · DOI {esc(meta.doi)}</span>
      </div>
    </div>
  </footer>
  {lightbox_html}
  <script src="{esc(p)}assets/app.js" defer></script>
</body>
</html>
"""


def render_home(lang: str, meta: ProjectMeta, base_url: str) -> str:
    s = STRINGS[lang]
    h = s["hero"]
    t = s["try"]
    ts = s["tables_sec"]
    vs = s["verify_sec"]
    fs = s["figures_sec"]
    ns = s["nonlin_sec"]
    dl = s["direct_dl"]
    ex = s["extras_sec"]

    rel_dir = "" if lang == "en" else "fr"
    p = root_prefix(rel_dir)
    lp = lang_prefix(lang)
    v = meta.version

    win_exe_url = release_asset_url(v, f"Variance-{v}-windows-x64.exe")
    win_zip_url = release_asset_url(v, f"Variance-{v}-windows-x64.zip")
    mac_arm_url = release_asset_url(v, f"Variance-{v}-macos-arm64.dmg")
    mac_x64_url = release_asset_url(v, f"Variance-{v}-macos-x64.dmg")
    lin_tgz_url = release_asset_url(v, f"Variance-{v}-linux-x64.tar.gz")
    sums_url = release_asset_url(v, "SHA256SUMS.txt")

    table_cols = "".join(
        f'<div class="col-item"><h3>{esc(t)}</h3><p>{esc(d)}</p></div>'
        for t, d in ts["items"]
    )

    v_tabs = "".join(
        f'<button type="button" class="code-tab" role="tab" data-code-tab '
        f'aria-selected="{"true" if i == 0 else "false"}">{esc(lbl)}</button>'
        for i, (_, lbl) in enumerate(vs["tabs"])
    )
    val_summary = vs["validation_summary"].format(
        r_version=meta.r_version,
        r_seed=meta.r_seed,
        r_comparisons=fmt_num(meta.r_comparisons, lang),
        r_quantities=fmt_num(meta.r_quantities, lang),
        py_scripts=fmt_num(meta.py_scripts, lang),
    )

    plates_html = "".join(
        f'<figure class="plate">'
        f'<div class="plate-canvas" data-lightbox data-caption="{esc(pt)} : {esc(pd)}">'
        f'<img src="{esc(p)}img/{esc(img_name)}" width="920" height="650" alt="{esc(pt)}" loading="lazy">'
        f"</div>"
        f'<figcaption><span class="plate-title">{esc(pt)}</span>'
        f'<span class="plate-desc">{esc(pd)}</span></figcaption>'
        f"</figure>"
        for img_name, pt, pd in fs["plates"]
    )

    preset_chips = "".join(
        f'<span class="preset-chip">{esc(j)}<span>{esc(d)}</span></span>'
        for j, d in JOURNAL_PRESETS
    )

    fam_rows = "".join(
        f'<tr><td style="font-weight:600;color:var(--ink-strong);white-space:nowrap;">{esc(fam)}</td>'
        f"<td>{esc(desc)}</td></tr>"
        for fam, desc in ns["families"]
    )
    fam_head = ("Famille", "Analyses incluses") if lang == "fr" else ("Family", "Included analyses")
    try_href = app_href(rel_dir, lang)
    web_items = "".join(f"<li>{ICON_CHECK}<span>{esc(item)}</span></li>" for item in t["web_items"])
    desk_items = "".join(f"<li>{ICON_PLUS}<span>{esc(item)}</span></li>" for item in t["desk_items"])
    guide_btn = "Lire le guide (20 chapitres)" if lang == "fr" else "Read the 20-chapter guide"
    zoom_note = "Cliquer sur une capture pour l'agrandir" if lang == "fr" else "Click any screenshot to view full size"

    body = f"""
    <section class="hero">
      <div class="wrap">
        <div class="hero-center">
          <img class="hero-icon" src="{esc(p)}assets/variance.png" width="56" height="56" alt="Variance">
          <h1 class="display-h1">{esc(h['title'])}</h1>
          <p class="section-lead">{esc(h['subtitle'])}</p>

          <div class="hero-primary-cta">
            <a class="btn btn-primary btn-lg" href="{esc(try_href)}" data-app-link>
              {ICON_PLAY}<span>{esc(t['cta'])}</span>
            </a>
            <a class="btn btn-secondary btn-lg" href="{esc(page_rel_href(rel_dir, f'{lp}download/'))}"
               data-os-direct-dl
               data-label-windows="{esc(h['dl_primary_win'])}"
               data-href-windows="{esc(win_exe_url)}"
               data-label-macos="{esc(h['dl_primary_mac'])}"
               data-href-macos="{esc(mac_arm_url)}"
               data-label-linux="{esc(h['dl_primary_lin'])}"
               data-href-linux="{esc(lin_tgz_url)}">
              {ICON_DOWNLOAD}<span>{esc(h['dl_primary_default'])} v{esc(v)}</span>
            </a>
          </div>
          <p class="hero-try-note">{esc(t['note'])}<span class="small-screen-note">{esc(t['small_screen'])}</span></p>

          <div class="quick-dl-bar" aria-label="Direct downloads">
            <a class="quick-dl-chip" href="{esc(win_exe_url)}">{ICON_DOWNLOAD}{esc(h['dl_win'])}</a>
            <a class="quick-dl-chip" href="{esc(win_zip_url)}">{ICON_DOWNLOAD}{esc(h['dl_win_zip'])}</a>
            <a class="quick-dl-chip" href="{esc(mac_arm_url)}">{ICON_DOWNLOAD}{esc(h['dl_mac_arm'])}</a>
            <a class="quick-dl-chip" href="{esc(mac_x64_url)}">{ICON_DOWNLOAD}{esc(h['dl_mac_x64'])}</a>
            <a class="quick-dl-chip" href="{esc(lin_tgz_url)}">{ICON_DOWNLOAD}{esc(h['dl_linux'])}</a>
          </div>

          <p class="hero-meta-line">{esc(h['meta'].format(version=v))} · <a href="{esc(page_rel_href(rel_dir, f'{lp}guide/'))}">{esc(guide_btn)}</a></p>
        </div>

        <figure class="app-shot">
          <div class="app-shot-frame shot-theme-aware hero-stage" data-hero-frame>
            <img class="shot-light" src="{esc(p)}img/apercu.png" width="1440" height="900" alt="{esc(h['caption'])}" loading="eager">
            <img class="shot-dark" src="{esc(p)}img/theme-sombre.png" width="1440" height="900" alt="{esc(h['caption'])}" loading="lazy">
            <img class="shot-demo" data-src="{esc(p)}img/demo.gif" width="960" height="600" alt="{esc(h['caption'])}">
            <a class="stage-launch" href="{esc(try_href)}&amp;sheet=Layout" data-app-link data-app-launch
               data-frame-title="{esc(t['frame_title'])}">
              <span class="stage-launch-pill">{ICON_PLAY}<span>{esc(t['launch'])}</span></span>
              <span class="stage-launch-sub">{esc(t['launch_sub'])}</span>
            </a>
          </div>
          <figcaption class="app-shot-bar">
            <span data-hero-caption data-live-caption="{esc(t['live_caption'])}">{esc(h['caption'])}</span>
            <span class="app-shot-actions">
              <button type="button" class="btn btn-quiet" data-demo-toggle
                      data-label-play="{esc(h['demo_play'])}"
                      data-label-stop="{esc(h['demo_stop'])}"
                      aria-pressed="false">{esc(h['demo_play'])}</button>
              <button type="button" class="btn btn-quiet" data-app-fullscreen hidden>{esc(t['fullscreen'])}</button>
              <button type="button" class="btn btn-quiet" data-app-close hidden>{esc(t['close'])}</button>
            </span>
          </figcaption>
        </figure>
      </div>
    </section>

    <section class="band" id="online">
      <div class="wrap">
        <h2 class="section-h2">{esc(t['sec_title'])}</h2>
        <p class="section-lead">{esc(t['sec_lead'])}</p>
        <div class="dual-grid">
          <div class="panel-card">
            <div>
              <h3>{esc(t['web_title'])}</h3>
              <ul class="check-list">{web_items}</ul>
            </div>
            <div class="panel-card-foot">
              <a class="btn btn-primary" href="{esc(try_href)}" data-app-link>{ICON_PLAY}<span>{esc(t['cta'])}</span></a>
            </div>
          </div>
          <div class="panel-card">
            <div>
              <h3>{esc(t['desk_title'])}</h3>
              <ul class="check-list check-list-plus">{desk_items}</ul>
            </div>
            <div class="panel-card-foot">
              <a class="btn btn-secondary" href="{esc(page_rel_href(rel_dir, f'{lp}download/'))}">{ICON_DOWNLOAD}<span>{esc(h['dl_primary_default'])}</span></a>
            </div>
          </div>
        </div>
      </div>
    </section>

    <section class="band band-subtle" id="tables">
      <div class="wrap">
        <h2 class="section-h2">{esc(ts['title'])}</h2>
        <p class="section-lead">{esc(ts['lead'])}</p>
        <figure class="app-shot" style="margin-top:26px;">
          <div class="app-shot-frame" data-lightbox data-caption="{esc(ts['caption'])}">
            <img src="{esc(p)}img/table-donnees.png" width="1440" height="900" alt="{esc(ts['caption'])}" loading="lazy">
          </div>
          <figcaption class="app-shot-bar">
            <span>{esc(ts['caption'])}</span>
            <span>{esc(zoom_note)}</span>
          </figcaption>
        </figure>
        <div class="cols-3">{table_cols}</div>
      </div>
    </section>

    <section class="band" id="verification">
      <div class="wrap">
        <h2 class="section-h2">{esc(vs['title'])}</h2>
        <p class="section-lead">{esc(vs['lead'])}</p>

        <div class="verify-grid">
          <figure class="shot-card">
            <div class="shot-card-media" data-lightbox data-caption="{esc(vs['img_caption'])}">
              <img src="{esc(p)}img/resultats-anova.png" width="1080" height="610" alt="{esc(vs['img_caption'])}" loading="lazy">
            </div>
            <figcaption>{esc(vs['img_caption'])}</figcaption>
          </figure>

          <div class="code-box" data-code-box>
            <div class="code-box-bar">
              <div class="code-tabs" role="tablist">{v_tabs}</div>
              <button type="button" class="code-copy-btn" data-copy-target="@active-code" data-copied="{esc(ex['copied'])}">{esc(ex['copy'])}</button>
            </div>
            <pre class="code-panel is-active" data-code-panel><code>{highlight_code(CHECK_OUTPUT_SAMPLE, 'output')}</code></pre>
            <pre class="code-panel" data-code-panel><code>{highlight_code(CHECK_R_SAMPLE, 'r')}</code></pre>
            <pre class="code-panel" data-code-panel><code>{highlight_code(CHECK_PY_SAMPLE, 'python')}</code></pre>
          </div>
        </div>

        <div class="validation-strip">
          <span>{esc(val_summary)}</span>
          <a href="{esc(page_rel_href(rel_dir, f'{lp}validation/'))}">{esc(vs['validation_link'])} &rarr;</a>
        </div>
      </div>
    </section>

    <section class="band band-subtle" id="figures">
      <div class="wrap">
        <h2 class="section-h2">{esc(fs['title'])}</h2>
        <p class="section-lead">{esc(fs['lead'])}</p>

        <div class="plate-grid">{plates_html}</div>

        <div class="pub-meta">
          <div>
            <p class="pub-meta-label">{esc(fs['presets_label'])}</p>
            <div class="preset-chips">{preset_chips}</div>
          </div>
          <div>
            <p class="pub-meta-label">{esc(fs['exports_label'])}</p>
            <p style="margin:0;font-size:13.5px;color:var(--ink-2);line-height:1.55;">{esc(fs['exports_val'])}</p>
          </div>
        </div>
      </div>
    </section>

    <section class="band" id="analyses">
      <div class="wrap">
        <h2 class="section-h2">{esc(ns['title'])}</h2>
        <p class="section-lead">{esc(ns['lead'])}</p>

        <div class="nonlin-shots">
          <figure class="shot-card">
            <div class="shot-card-media" data-lightbox data-caption="{esc(ns['cap_left'])}">
              <img src="{esc(p)}img/regression-parametres.png" width="734" height="620" alt="{esc(ns['cap_left'])}" loading="lazy">
            </div>
            <figcaption>{esc(ns['cap_left'])}</figcaption>
          </figure>
          <figure class="shot-card">
            <div class="shot-card-media" data-lightbox data-caption="{esc(ns['cap_right'])}">
              <img src="{esc(p)}img/regression-resultats.png" width="965" height="1140" alt="{esc(ns['cap_right'])}" loading="lazy">
            </div>
            <figcaption>{esc(ns['cap_right'])}</figcaption>
          </figure>
        </div>

        <div class="table-wrap" style="margin-top:26px;">
          <table class="data-table">
            <thead><tr><th>{esc(fam_head[0])}</th><th>{esc(fam_head[1])}</th></tr></thead>
            <tbody>{fam_rows}</tbody>
          </table>
        </div>
      </div>
    </section>

    <section class="band band-subtle" id="download">
      <div class="wrap">
        <h2 class="section-h2">{esc(dl['title'].format(version=v))}</h2>
        <p class="section-lead">{esc(dl['lead'])}</p>
        {_download_cards_html(lang, meta, rel_dir)}
        <p style="margin:18px 0 0;font-size:13.5px;color:var(--ink-2);">
          <a href="{esc(sums_url)}">SHA256SUMS.txt</a> ·
          <a href="{esc(page_rel_href(rel_dir, f'{lp}download/'))}">{esc(dl['more_link'])}</a> ·
          <a href="{esc(LATEST_RELEASE_URL)}" target="_blank" rel="noopener">GitHub Releases</a>
        </p>
      </div>
    </section>

    <section class="band">
      <div class="wrap">
        <div class="dual-grid">
          <div class="panel-card">
            <div>
              <h3>{esc(ex['prism_title'])}</h3>
              <p>{esc(ex['prism_text'])}</p>
              <p style="margin-top:12px;">
                <a href="{esc(page_rel_href(rel_dir, f'{lp}prism/'))}">{esc(ex['prism_link'])} &rarr;</a>
              </p>
            </div>
            <div style="padding-top:16px;border-top:1px solid var(--border);">
              <h3>{esc(ex['cli_title'])}</h3>
              <p style="margin-bottom:12px;">{esc(ex['cli_text'])}</p>
              <div class="code-box">
                <div class="code-box-bar">
                  <span class="mono" style="font-size:11.5px;color:var(--ink-3);padding:7px 0;">variance-cli</span>
                  <button type="button" class="code-copy-btn" data-copy-target="#cli-snippet" data-copied="{esc(ex['copied'])}">{esc(ex['copy'])}</button>
                </div>
                <pre id="cli-snippet" class="code-panel is-active"><code>{highlight_code(CLI_SAMPLE, 'cli')}</code></pre>
              </div>
            </div>
          </div>

          <div class="panel-card">
            <div>
              <h3>{esc(ex['cite_title'])}</h3>
              <p>{esc(ex['cite_text'].format(doi=meta.doi))}</p>
            </div>
            <div class="code-box">
              <div class="code-box-bar">
                <span class="mono" style="font-size:11.5px;color:var(--ink-3);padding:7px 0;">CITATION.cff / BibTeX</span>
                <button type="button" class="code-copy-btn" data-copy-target="#bibtex-code" data-copied="{esc(ex['copied'])}">{esc(ex['copy_bibtex'])}</button>
              </div>
              <pre id="bibtex-code" class="code-panel is-active"><code>{esc(bibtex_block(meta))}</code></pre>
            </div>
            <div style="display:flex;flex-wrap:wrap;gap:10px;">
              <a class="btn btn-secondary" href="{esc(meta.doi_url)}" target="_blank" rel="noopener">Zenodo ({esc(meta.doi)})</a>
              <a class="btn btn-quiet" href="{esc(REPO_URL)}" target="_blank" rel="noopener">GitHub</a>
            </div>
          </div>
        </div>
      </div>
    </section>
    """

    ld = {
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "Variance",
        "applicationCategory": "ScientificApplication",
        "operatingSystem": "Windows, macOS, Linux, Web browser",
        "softwareVersion": meta.version,
        "license": "https://www.gnu.org/licenses/gpl-3.0.html",
        "url": f"{base_url.rstrip('/')}/",
        "downloadUrl": LATEST_RELEASE_URL,
        "codeRepository": REPO_URL,
        "identifier": meta.doi_url,
        "author": {"@type": "Person", "name": "Maxime Deprince"},
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
        "description": s["site_desc"],
    }

    return render_shell(
        lang=lang,
        rel_dir=rel_dir,
        active_nav="home",
        title=s["site_title"],
        description=s["site_desc"],
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir="",
        fr_rel_dir="fr",
        json_ld=ld,
        has_lightbox=True,
    )


def render_download(lang: str, meta: ProjectMeta, base_url: str) -> str:
    s = STRINGS[lang]
    dp = s["download_page"]
    ex = s["extras_sec"]
    v = meta.version
    rel_dir = "download" if lang == "en" else "fr/download"
    win_exe = f"Variance-{v}-windows-x64.exe"
    sums_url = release_asset_url(v, "SHA256SUMS.txt")

    sha_cmd = (
        f"# Linux / macOS\n"
        f"sha256sum --ignore-missing -c SHA256SUMS.txt\n"
        f"shasum -a 256 -c SHA256SUMS.txt\n\n"
        f"# Windows (PowerShell)\n"
        f"Get-FileHash .\\{win_exe} -Algorithm SHA256"
    )
    build_cmd = (
        f"git clone {REPO_URL}.git\n"
        "cd variance\n"
        "cargo build --release"
    )

    body = f"""
    <section class="page-hero">
      <div class="wrap">
        <h1 class="display-h1">{esc(dp['h1'].format(version=v))}</h1>
        <p class="section-lead">{esc(dp['lead'])}</p>
      </div>
    </section>

    <section class="band">
      <div class="wrap">
        {_try_strip(lang, rel_dir, 'strip_dl')}
        {_download_cards_html(lang, meta, rel_dir)}
        <div class="validation-strip">
          <span>{esc(dp['nightly_note'])}</span>
          <div style="display:flex;gap:12px;flex-wrap:wrap;">
            <a href="{esc(sums_url)}">SHA256SUMS.txt</a>
            <a href="{esc(LATEST_RELEASE_URL)}" target="_blank" rel="noopener">{esc(dp['all_releases'])}</a>
          </div>
        </div>
      </div>
    </section>

    <section class="band band-subtle">
      <div class="wrap">
        <div class="dual-grid">
          <div class="panel-card">
            <div>
              <h2>{esc(dp['checksums_title'])}</h2>
              <p>{"Comparez l'empreinte SHA-256 du fichier téléchargé avec SHA256SUMS.txt." if lang == "fr" else "Compare your downloaded file's SHA-256 hash against SHA256SUMS.txt."}</p>
            </div>
            <div class="code-box">
              <div class="code-box-bar">
                <span class="mono" style="font-size:11.5px;color:var(--ink-3);padding:7px 0;">SHA-256</span>
                <button type="button" class="code-copy-btn" data-copy-target="#sha-cmd" data-copied="{esc(ex['copied'])}">{esc(ex['copy'])}</button>
              </div>
              <pre id="sha-cmd" class="code-panel is-active"><code>{highlight_code(sha_cmd, 'cli')}</code></pre>
            </div>
          </div>

          <div class="panel-card">
            <div>
              <h2>{esc(dp['source_title'])}</h2>
              <p>{esc(dp['source_note'])}</p>
            </div>
            <div class="code-box">
              <div class="code-box-bar">
                <span class="mono" style="font-size:11.5px;color:var(--ink-3);padding:7px 0;">Cargo</span>
                <button type="button" class="code-copy-btn" data-copy-target="#build-cmd" data-copied="{esc(ex['copied'])}">{esc(ex['copy'])}</button>
              </div>
              <pre id="build-cmd" class="code-panel is-active"><code>{highlight_code(build_cmd, 'cli')}</code></pre>
            </div>
          </div>
        </div>
      </div>
    </section>
    """

    return render_shell(
        lang=lang,
        rel_dir=rel_dir,
        active_nav="download",
        title=dp["title"],
        description=dp["desc"],
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir="download",
        fr_rel_dir="fr/download",
    )


def render_validation(lang: str, meta: ProjectMeta, base_url: str) -> str:
    s = STRINGS[lang]
    vp = s["validation_page"]
    rel_dir = "validation" if lang == "en" else "fr/validation"

    r_tr = "".join(
        f"<tr>"
        f'<td class="mono">{esc(row["analysis"])}</td>'
        f'<td class="num-col">{esc(row["cases"])}</td>'
        f'<td class="num-col">{esc(row["agree"])}</td>'
        f'<td class="num-col">{esc(row["both_refuse"])}</td>'
        f'<td class="num-col">{esc(row["not_covered"])}</td>'
        f'<td class="num-col">{esc(row["differ"])}</td>'
        f'<td class="num-col"><span class="ok-pill">{esc(row["agreement"])}</span></td>'
        f'<td class="mono" style="font-size:12px;color:var(--ink-2);">{esc(row["worst"])}</td>'
        f"</tr>"
        for row in meta.r_rows
    )

    py_tr = "".join(
        f"<tr>"
        f'<td class="mono">{esc(row["id"])}</td>'
        f'<td>{esc(row["name"])}</td>'
        f'<td class="num-col">{esc(row["scripts"])}</td>'
        f'<td class="num-col">{esc(row["values"])}</td>'
        f'<td class="num-col">{esc(row["declined"])}</td>'
        f'<td class="num-col">{esc(row["disagreements"])}</td>'
        f'<td class="num-col"><span class="ok-pill">{esc(row["agreement"])}</span></td>'
        f"</tr>"
        for row in meta.py_rows
    )

    tol_cards = "".join(
        f'<div class="stat-box"><div class="mono" style="font-weight:600;color:var(--accent);margin-bottom:6px;">{esc(k)}</div>'
        f'<p style="margin:0;font-size:13.5px;color:var(--ink-2);">{esc(desc)}</p></div>'
        for k, desc in vp["tolerances"]
    )

    if lang == "fr":
        r_cols = ("Analyse (référence)", "Cas", "Accords", "Refus mutuels", "Hors couverture", "Écarts", "Taux d’accord", "Pire écart (× tol.)")
        py_cols = ("ID", "Analyse", "Scripts", "Valeurs", "Check in R", "Écarts", "Accord")
        stats_strip = [
            (fmt_num(meta.r_comparisons, lang), "Comparaisons R & NIST", f"Graine {meta.r_seed} · {fmt_num(meta.r_cases, lang)} cas · {fmt_num(meta.r_quantities, lang)} valeurs"),
            (meta.r_discrepancies, "Écarts R et NIST", meta.r_agreement.replace(".", ",").replace("%", " %") + " d’accord"),
            (fmt_num(meta.py_scripts, lang), "Scripts Python", f"{fmt_num(meta.py_quantities, lang)} valeurs · {meta.py_stack}"),
            (fmt_num(meta.frozen_cases, lang), "Cas figés en CI", "Exécutés dans cargo test"),
        ]
    else:
        r_cols = ("Analysis (reference)", "Cases", "Agree", "Both refuse", "Not covered", "Differ", "Agreement", "Worst dev. (× tol.)")
        py_cols = ("ID", "Analysis", "Scripts", "Values", "Check in R", "Differ", "Agreement")
        stats_strip = [
            (fmt_num(meta.r_comparisons, lang), "R & NIST comparisons", f"Seed {meta.r_seed} · {fmt_num(meta.r_cases, lang)} cases · {fmt_num(meta.r_quantities, lang)} values"),
            (meta.r_discrepancies, "R & NIST discrepancies", f"{meta.r_agreement} agreement"),
            (fmt_num(meta.py_scripts, lang), "Python scripts", f"{fmt_num(meta.py_quantities, lang)} values · {meta.py_stack}"),
            (meta.frozen_cases, "Frozen CI cases", "Checked inside cargo test"),
        ]

    strip_html = "".join(
        f'<div class="stat-box"><div class="stat-box-val">{esc(a)}</div>'
        f'<div class="stat-box-label">{esc(b)}</div><div class="stat-box-sub">{esc(c)}</div></div>'
        for a, b, c in stats_strip
    )

    body = f"""
    <section class="page-hero">
      <div class="wrap">
        <h1 class="display-h1">{esc(vp['h1'])}</h1>
        <p class="section-lead">{esc(vp['lead'])}</p>
        <div class="stat-row-4" style="margin-top:26px;">{strip_html}</div>
      </div>
    </section>

    <section class="band">
      <div class="wrap" data-validation-tables>
        <div class="val-controls">
          <div class="seg-tabs" role="tablist">
            <button type="button" class="seg-tab" role="tab" data-val-tab aria-selected="true">{esc(vp['tab_r'].format(n=len(meta.r_rows)))}</button>
            <button type="button" class="seg-tab" role="tab" data-val-tab aria-selected="false">{esc(vp['tab_py'].format(n=len(meta.py_rows)))}</button>
          </div>
          <input type="search" class="filter-input" data-val-filter placeholder="{esc(vp['filter_placeholder'])}" aria-label="{esc(vp['filter_placeholder'])}">
        </div>

        <div class="val-pane is-active" data-val-pane>
          <div class="table-wrap">
            <table class="data-table">
              <thead><tr>
                <th>{esc(r_cols[0])}</th><th class="num-col">{esc(r_cols[1])}</th>
                <th class="num-col">{esc(r_cols[2])}</th><th class="num-col">{esc(r_cols[3])}</th>
                <th class="num-col">{esc(r_cols[4])}</th><th class="num-col">{esc(r_cols[5])}</th>
                <th>{esc(r_cols[6])}</th>
              </tr></thead>
              <tbody>{r_tr}</tbody>
            </table>
          </div>
        </div>

        <div class="val-pane" data-val-pane>
          <div class="table-wrap">
            <table class="data-table">
              <thead><tr>
                <th>{esc(py_cols[0])}</th><th>{esc(py_cols[1])}</th>
                <th class="num-col">{esc(py_cols[2])}</th><th class="num-col">{esc(py_cols[3])}</th>
                <th class="num-col">{esc(py_cols[4])}</th><th class="num-col">{esc(py_cols[5])}</th>
                <th class="num-col">{esc(py_cols[6])}</th>
              </tr></thead>
              <tbody>{py_tr}</tbody>
            </table>
          </div>
        </div>
      </div>
    </section>

    <section class="band band-subtle">
      <div class="wrap">
        <h2 class="section-h2">{esc(vp['tolerances_title'])}</h2>
        <div class="stat-row-4" style="margin-top:20px;">{tol_cards}</div>
        <p style="margin-top:24px;font-size:13.5px;color:var(--ink-2);">
          <strong>{esc(vp['raw_links_title'])} :</strong>
          <a href="{esc(REPO_URL)}/blob/main/validation/REPORT.md" target="_blank" rel="noopener">REPORT.md</a> ·
          <a href="{esc(REPO_URL)}/blob/main/validation/PYTHON_REPORT.md" target="_blank" rel="noopener">PYTHON_REPORT.md</a> ·
          <a href="{esc(REPO_URL)}/blob/main/validation/DISCREPANCIES.md" target="_blank" rel="noopener">DISCREPANCIES.md</a>
        </p>
      </div>
    </section>
    """

    return render_shell(
        lang=lang,
        rel_dir=rel_dir,
        active_nav="validation",
        title=vp["title"],
        description=vp["desc"],
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir="validation",
        fr_rel_dir="fr/validation",
    )


def render_prism(lang: str, meta: ProjectMeta, base_url: str) -> str:
    s = STRINGS[lang]
    pp = s["prism_page"]
    rel_dir = "prism" if lang == "en" else "fr/prism"
    lp = lang_prefix(lang)

    tr_rows = "".join(
        f'<tr><td class="mono" style="white-space:nowrap;font-weight:600;">{esc(fmt)}</td>'
        f"<td>{esc(in_txt)}</td><td>{esc(note_txt)}</td></tr>"
        for fmt, in_txt, note_txt in pp["transfer_rows"]
    )
    cmd_rows = "".join(
        f'<tr><td style="font-weight:600;color:var(--ink-strong);">{esc(a)}</td><td>{esc(b)}</td></tr>'
        for a, b in pp["commands"]
    )

    h_cols = (
        ("Format", "Importé dans Variance", "Points à vérifier")
        if lang == "fr"
        else ("Format", "Imported into Variance", "What stays / what to check")
    )
    c_cols = (
        ("Tâche habituelle", "Équivalent dans Variance")
        if lang == "fr"
        else ("Familiar task", "Where to find it in Variance")
    )

    body = f"""
    <section class="page-hero">
      <div class="wrap">
        <h1 class="display-h1">{esc(pp['h1'])}</h1>
        <p class="section-lead">{esc(pp['lead'])}</p>
        <div style="display:flex;flex-wrap:wrap;gap:10px;margin-top:20px;">
          <a class="btn btn-primary" href="{esc(page_rel_href(rel_dir, f'{lp}download/'))}">{ICON_DOWNLOAD}<span>{esc(s['hero']['dl_primary_default'])}</span></a>
          <a class="btn btn-secondary" href="{esc(page_rel_href(rel_dir, f'{lp}guide/07-prism-transition/'))}">{esc(pp['cta_guide'])}</a>
        </div>
      </div>
    </section>

    <section class="band">
      <div class="wrap">
        {_try_strip(lang, rel_dir, 'strip_prism', demo=False)}
        <h2 class="section-h2">{esc(pp['transfer_title'])}</h2>
        <div class="table-wrap" style="margin-top:20px;">
          <table class="data-table">
            <thead><tr><th>{esc(h_cols[0])}</th><th>{esc(h_cols[1])}</th><th>{esc(h_cols[2])}</th></tr></thead>
            <tbody>{tr_rows}</tbody>
          </table>
        </div>
      </div>
    </section>

    <section class="band band-subtle">
      <div class="wrap">
        <h2 class="section-h2">{esc(pp['commands_title'])}</h2>
        <div class="table-wrap" style="margin-top:20px;">
          <table class="data-table">
            <thead><tr><th>{esc(c_cols[0])}</th><th>{esc(c_cols[1])}</th></tr></thead>
            <tbody>{cmd_rows}</tbody>
          </table>
        </div>
        <p class="prism-footnote">{esc(s['footer']['trademark'])}</p>
      </div>
    </section>
    """

    return render_shell(
        lang=lang,
        rel_dir=rel_dir,
        active_nav="prism",
        title=pp["title"],
        description=pp["desc"],
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir="prism",
        fr_rel_dir="fr/prism",
    )


def render_linux(lang: str, meta: ProjectMeta, base_url: str) -> str:
    s = STRINGS[lang]
    lp_data = s["linux_page"]
    ex = s["extras_sec"]
    rel_dir = "linux" if lang == "en" else "fr/linux"
    lp = lang_prefix(lang)
    v = meta.version
    lin_tgz = f"Variance-{v}-linux-x64.tar.gz"

    cards = "".join(
        f'<div class="info-card"><h3>{esc(t)}</h3><p>{esc(d)}</p></div>'
        for t, d in lp_data["highlights"]
    )

    install_cmd = (
        f"curl -LO {release_asset_url(v, lin_tgz)}\n"
        f"tar -xzf {lin_tgz}\n"
        f"cd Variance-{v}-linux-x64\n"
        "./install.sh\n\n"
        "variance &\n"
        "variance-cli --help"
    )
    build_cmd = (
        "# Debian / Ubuntu\n"
        "sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev \\\n"
        "  libgtk-3-dev libasound2-dev xdg-desktop-portal\n\n"
        f"git clone {REPO_URL}.git && cd variance\n"
        "cargo build --release"
    )

    body = f"""
    <section class="page-hero">
      <div class="wrap">
        <h1 class="display-h1">{esc(lp_data['h1'])}</h1>
        <p class="section-lead">{esc(lp_data['lead'])}</p>
        <div style="display:flex;flex-wrap:wrap;gap:10px;margin-top:20px;">
          <a class="btn btn-primary" href="{esc(release_asset_url(v, lin_tgz))}">{ICON_DOWNLOAD}<span>{esc(lin_tgz)}</span></a>
          <a class="btn btn-secondary" href="{esc(page_rel_href(rel_dir, f'{lp}download/'))}">{"Toutes les plateformes" if lang == "fr" else "All platforms & SHA-256"}</a>
        </div>
      </div>
    </section>

    <section class="band">
      <div class="wrap">
        <div class="info-grid-2">{cards}</div>
      </div>
    </section>

    <section class="band band-subtle">
      <div class="wrap">
        <div class="dual-grid">
          <div class="panel-card">
            <div>
              <h2>{esc(lp_data['install_title'])}</h2>
              <p>{"L'archive inclut le binaire graphique, variance-cli, l'icône et variance.desktop." if lang == "fr" else "The release tarball includes the desktop app, variance-cli, icon, and variance.desktop."}</p>
            </div>
            <div class="code-box">
              <div class="code-box-bar">
                <span class="mono" style="font-size:11.5px;color:var(--ink-3);padding:7px 0;">bash</span>
                <button type="button" class="code-copy-btn" data-copy-target="#lin-install" data-copied="{esc(ex['copied'])}">{esc(ex['copy'])}</button>
              </div>
              <pre id="lin-install" class="code-panel is-active"><code>{highlight_code(install_cmd, 'cli')}</code></pre>
            </div>
          </div>

          <div class="panel-card">
            <div>
              <h2>{esc(lp_data['build_title'])}</h2>
              <p>{"Nécessite Rust stable 1.89+ (édition 2024)." if lang == "fr" else "Requires Rust stable 1.89+ (edition 2024)."}</p>
            </div>
            <div class="code-box">
              <div class="code-box-bar">
                <span class="mono" style="font-size:11.5px;color:var(--ink-3);padding:7px 0;">Cargo</span>
                <button type="button" class="code-copy-btn" data-copy-target="#lin-build" data-copied="{esc(ex['copied'])}">{esc(ex['copy'])}</button>
              </div>
              <pre id="lin-build" class="code-panel is-active"><code>{highlight_code(build_cmd, 'cli')}</code></pre>
            </div>
          </div>
        </div>
      </div>
    </section>
    """

    return render_shell(
        lang=lang,
        rel_dir=rel_dir,
        active_nav="linux",
        title=lp_data["title"],
        description=lp_data["desc"],
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir="linux",
        fr_rel_dir="fr/linux",
    )


def _render_guide_sidebar(
    *,
    lang: str,
    rel_dir: str,
    chapters: list[ChapterInfo],
    current_file: str,
) -> str:
    gui = STRINGS[lang]["guide_ui"]
    lp = lang_prefix(lang)
    p = root_prefix(rel_dir)
    index_url = f"{p}assets/guide-index-{lang}.json"
    chapter_base = page_rel_href(rel_dir, f"{lp}guide/")

    home_href = page_rel_href(rel_dir, f"{lp}guide/")
    home_cls = " is-current" if current_file == "00-index" else ""

    parts_html = [
        f'<ul class="toc-list"><li><a class="toc-link{home_cls}" href="{esc(home_href)}">'
        f'<span class="toc-num">00</span><span>{esc(gui["home_link"])}</span></a></li></ul>'
    ]
    for part_num, part_key in [(1, "part1_name"), (2, "part2_name")]:
        items = []
        for ch in chapters:
            if ch.part != part_num:
                continue
            href = page_rel_href(rel_dir, f"{lp}guide/{ch.file}/")
            cur = " is-current" if ch.file == current_file else ""
            items.append(
                f'<li><a class="toc-link{cur}" href="{esc(href)}">'
                f'<span class="toc-num">{ch.number:02d}</span><span>{esc(ch.title)}</span></a></li>'
            )
        parts_html.append(
            f'<div class="toc-part-title">{esc(gui[part_key])}</div>'
            f'<ul class="toc-list">{"".join(items)}</ul>'
        )

    return f"""
    <aside class="guide-sidebar" aria-label="Guide navigation">
      <div class="guide-search-wrap">
        {ICON_SEARCH}
        <input type="search" class="guide-search-input" data-guide-search
               data-index-url="{esc(index_url)}"
               data-chapter-base="{esc(chapter_base)}"
               data-msg-empty="{esc(gui['search_empty'])}"
               data-msg-hint="{esc(gui['search_hint'])}"
               data-msg-count="{esc(gui['search_results'])}"
               placeholder="{esc(gui['search_placeholder'])}"
               aria-label="{esc(gui['search_placeholder'])}">
        <button type="button" class="guide-search-clear" data-guide-search-clear aria-label="Clear">&times;</button>
      </div>
      {"".join(parts_html)}
    </aside>
    """


def render_guide_home(
    lang: str,
    chapters: list[ChapterInfo],
    meta: ProjectMeta,
    base_url: str,
) -> str:
    gui = STRINGS[lang]["guide_ui"]
    rel_dir = "guide" if lang == "en" else "fr/guide"
    lp = lang_prefix(lang)

    non_home = [c for c in chapters if c.part > 0]
    total_hours = round(sum(c.minutes for c in non_home) / 60.0)
    first_p1 = next(c for c in non_home if c.part == 1)
    first_p2 = next(c for c in non_home if c.part == 2)

    part_sections = []
    for part_num, name_k, blurb_k in [
        (1, "part1_name", "part1_blurb"),
        (2, "part2_name", "part2_blurb"),
    ]:
        cards = []
        for ch in non_home:
            if ch.part != part_num:
                continue
            href = page_rel_href(rel_dir, f"{lp}guide/{ch.file}/")
            cards.append(
                f'<a class="chapter-card" href="{esc(href)}">'
                f'<span class="chapter-card-num">{ch.number:02d}</span>'
                f'<div><div class="chapter-card-top">'
                f'<span class="chapter-card-title">{esc(ch.title)}</span>'
                f'<span class="chapter-card-min">{ch.minutes} min</span>'
                f'</div><div class="chapter-card-desc">{esc(ch.summary)}</div></div>'
                f"</a>"
            )
        part_sections.append(
            f'<section class="guide-part-block">'
            f"<h2>{esc(gui[name_k])}</h2>"
            f'<p class="guide-part-blurb">{esc(gui[blurb_k])}</p>'
            f'<div class="chapter-card-grid">{"".join(cards)}</div>'
            f"</section>"
        )

    sidebar = _render_guide_sidebar(lang=lang, rel_dir=rel_dir, chapters=chapters, current_file="00-index")
    home_ch = chapters[0]

    body = f"""
    <div class="guide-shell guide-home-shell">
      {sidebar}
      <div class="guide-main" style="max-width:850px;">
        <div class="guide-mobile-bar">
          <button type="button" class="btn btn-quiet" data-toc-toggle aria-expanded="false">{ICON_MENU}<span>{esc(gui['toc_toggle'])}</span></button>
        </div>
        <div class="guide-search-results" data-guide-search-results></div>
        <article data-guide-article>
          <header class="chapter-header">
            <h1>{esc(gui['h1'])}</h1>
            <p class="section-lead" style="margin-bottom:12px;">{esc(gui['lead'])}</p>
            <div class="chapter-meta">
              <span>{esc(gui['chapters_count'].format(n=len(non_home)))}</span>
              <span>·</span>
              <span>{esc(gui['hours_reading'].format(h=total_hours))}</span>
              <span>·</span>
              <span>{esc(gui['bilingual_badge'])}</span>
            </div>
            <div style="display:flex;flex-wrap:wrap;gap:10px;margin-top:16px;">
              <a class="btn btn-primary" href="{esc(page_rel_href(rel_dir, f'{lp}guide/{first_p1.file}/'))}">{esc(gui['start_user_guide'])}</a>
              <a class="btn btn-secondary" href="{esc(page_rel_href(rel_dir, f'{lp}guide/{first_p2.file}/'))}">{esc(gui['start_stats'])}</a>
            </div>
          </header>
          {"".join(part_sections)}
          <div class="prose" style="margin-top:38px;padding-top:26px;border-top:1px solid var(--border);">
            {home_ch.rendered.html}
          </div>
        </article>
      </div>
    </div>
    """

    return render_shell(
        lang=lang,
        rel_dir=rel_dir,
        active_nav="guide",
        title=gui["title"],
        description=gui["desc"],
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir="guide",
        fr_rel_dir="fr/guide",
    )


def render_guide_chapter(
    lang: str,
    chapters: list[ChapterInfo],
    idx: int,
    meta: ProjectMeta,
    base_url: str,
) -> str:
    gui = STRINGS[lang]["guide_ui"]
    ch = chapters[idx]
    rel_dir = f"guide/{ch.file}" if lang == "en" else f"fr/guide/{ch.file}"
    lp = lang_prefix(lang)

    part_label = gui["part1_name"] if ch.part == 1 else gui["part2_name"]
    crumb_txt = f"{part_label} · {gui['chapter_label']} {ch.number:02d}"
    sidebar = _render_guide_sidebar(lang=lang, rel_dir=rel_dir, chapters=chapters, current_file=ch.file)

    outline_items = "".join(
        f'<li><a href="#{esc(sec.slug)}">{esc(sec.title)}</a></li>'
        for sec in ch.rendered.sections
    )
    outline_html = (
        f'<aside class="guide-outline" aria-label="{esc(gui["on_this_page"])}">'
        f'<p class="outline-title">{esc(gui["on_this_page"])}</p>'
        f'<ul class="outline-list">{outline_items}</ul></aside>'
        if outline_items
        else "<div></div>"
    )

    prev_html = "<div></div>"
    if idx > 1:
        prev_ch = chapters[idx - 1]
        prev_href = page_rel_href(rel_dir, f"{lp}guide/{prev_ch.file}/")
        prev_html = (
            f'<a class="pager-card" href="{esc(prev_href)}">'
            f'<span class="pager-dir">&larr; {esc(gui["prev"])}</span>'
            f'<span class="pager-title">{esc(prev_ch.title)}</span></a>'
        )
    next_html = "<div></div>"
    if idx + 1 < len(chapters):
        next_ch = chapters[idx + 1]
        next_href = page_rel_href(rel_dir, f"{lp}guide/{next_ch.file}/")
        next_html = (
            f'<a class="pager-card pager-next" href="{esc(next_href)}">'
            f'<span class="pager-dir">{esc(gui["next"])} &rarr;</span>'
            f'<span class="pager-title">{esc(next_ch.title)}</span></a>'
        )

    desc = ch.summary or f"{ch.title} | {gui['h1']}"
    page_title = f"{ch.title} | {gui['h1']}"

    body = f"""
    <div class="guide-shell">
      {sidebar}
      <div class="guide-main">
        <div class="guide-mobile-bar">
          <button type="button" class="btn btn-quiet" data-toc-toggle aria-expanded="false">{ICON_MENU}<span>{esc(gui['toc_toggle'])}</span></button>
        </div>
        <div class="guide-search-results" data-guide-search-results></div>
        <article data-guide-article>
          <header class="chapter-header">
            <p class="chapter-crumb">{esc(crumb_txt)}</p>
            <h1>{esc(ch.title)}</h1>
            <div class="chapter-meta">
              <span>{esc(gui['min_read'].format(m=ch.minutes))}</span>
              <span>·</span>
              <span>{esc(gui['sections_count'].format(n=len(ch.rendered.sections)))}</span>
            </div>
          </header>
          <div class="prose">
            {ch.rendered.html}
          </div>
          <nav class="chapter-pager" aria-label="Chapter navigation">
            {prev_html}
            {next_html}
          </nav>
        </article>
      </div>
      {outline_html}
    </div>
    """

    ld = {
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": ch.title,
        "description": desc,
        "inLanguage": lang,
        "isPartOf": {"@type": "WebSite", "name": "Variance", "url": f"{base_url.rstrip('/')}/"},
    }

    return render_shell(
        lang=lang,
        rel_dir=rel_dir,
        active_nav="guide",
        title=page_title,
        description=desc,
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir=f"guide/{ch.file}",
        fr_rel_dir=f"fr/guide/{ch.file}",
        json_ld=ld,
        has_progress=True,
    )


def render_404(meta: ProjectMeta, base_url: str) -> str:
    base_path = urlparse(base_url).path.rstrip("/") + "/"
    body = f"""
    <section class="band" style="min-height:56vh;display:flex;align-items:center;">
      <div class="wrap">
        <h1 class="display-h1">Page not found</h1>
        <p class="section-lead" style="margin-bottom:22px;">
          The requested page does not exist or has moved.
        </p>
        <div style="display:flex;flex-wrap:wrap;gap:10px;">
          <a class="btn btn-primary" href="{esc(base_path)}">Variance Home</a>
          <a class="btn btn-secondary" href="{esc(base_path)}guide/">Read the Guide</a>
          <a class="btn btn-quiet" href="{esc(base_path)}fr/">Version française</a>
        </div>
      </div>
    </section>
    """
    rendered = render_shell(
        lang="en",
        rel_dir="",
        active_nav="",
        title="Page not found | Variance",
        description="Page not found.",
        body_html=body,
        meta=meta,
        base_url=base_url,
        en_rel_dir="",
        fr_rel_dir="fr",
    )
    rendered = rendered.replace('href="assets/', f'href="{base_path}assets/')
    rendered = rendered.replace('src="assets/', f'src="{base_path}assets/')
    rendered = rendered.replace('href="./"', f'href="{base_path}"')
    for seg in ("app/", "validation/", "prism/", "linux/", "guide/", "download/", "fr/"):
        rendered = rendered.replace(f'href="{seg}', f'href="{base_path}{seg}')
    return rendered
