"""Lightweight Markdown-to-HTML parser tailored to Variance's bilingual guide.

Mirrors the exact Markdown subset supported by `crates/variance/src/guide/markdown.rs`
(headings, paragraphs, standalone sibling chapter links, nested ordered/unordered lists,
code/formula blocks, tables, Tip/Pitfall callout blockquotes, horizontal rules, and
inline bold/italic/code/links), while producing clean semantic HTML with stable section
anchors and plain-text extraction for the client-side search index.
"""

from __future__ import annotations

import html
import re
import unicodedata
from dataclasses import dataclass, field


def strip_accents(text: str) -> str:
    nfkd = unicodedata.normalize("NFKD", text)
    return "".join(ch for ch in nfkd if not unicodedata.combining(ch))


def slugify(text: str) -> str:
    s = strip_accents(plain_text(text)).lower()
    s = re.sub(r"[^a-z0-9]+", "-", s).strip("-")
    return s or "section"


def plain_text(text: str) -> str:
    """Removes inline Markdown punctuation for headings, TOC labels, and search excerpts."""
    out = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    out = out.replace("`", "")
    # Remove matched bold/italic markers without eating literal multiplication stars.
    out = re.sub(r"\*\*(.+?)\*\*", r"\1", out)
    out = re.sub(r"(?<!\w)\*([^\s*][^*]*?)\*(?!\w)", r"\1", out)
    return out.strip()


_LINK_RE = re.compile(r"\[([^\]]+)\]\(([^)]+)\)")
# Code spans and links stand in the text as \x00<n>\x00 while the emphasis is applied.
_SPAN_RE = re.compile("\x00(\\d+)\x00")
# A bold run: one character, or several that neither start nor end with a space or a star.
# The one-character case comes first, so that `**X** and **Y**` gives two bold runs. The
# delimiters may not touch a letter, a digit or another star, which keeps the significance
# stars (`P < 0.01 (**)`) as they are.
_BOLD_RE = re.compile(r"(?<![\w*])\*\*([^\s*]|[^\s*].*?[^\s*])\*\*(?![\w*])")


def render_inline(text: str, link_resolver=None) -> str:
    """Converts inline Markdown (`code`, **bold**, *italic*, [label](href)) into safe HTML.

    Code spans and links are set aside first, so that nothing inside them is formatted; the
    emphasis is then applied to the whole line, so a bold run may contain code or a link.
    """
    pieces: list[str] = []
    spans: list[str] = []
    n = len(text)
    i = start = 0

    def set_aside(span_html: str, upto: int) -> None:
        pieces.append(html.escape(text[start:upto], quote=False))
        pieces.append(f"\x00{len(spans)}\x00")
        spans.append(span_html)

    while i < n:
        ch = text[i]
        if ch == "`":
            end = text.find("`", i + 1)
            if end != -1:
                set_aside(f"<code>{html.escape(text[i + 1 : end], quote=False)}</code>", i)
                i = start = end + 1
                continue
        elif ch == "[":
            m = _LINK_RE.match(text, i)
            if m:
                label_raw, href_raw = m.group(1), m.group(2)
                href = link_resolver(href_raw) if link_resolver else href_raw
                external = href.startswith(("http://", "https://"))
                attrs = ' target="_blank" rel="noopener"' if external else ""
                label_html = _format_emphasis(html.escape(label_raw, quote=False))
                set_aside(f'<a href="{html.escape(href, quote=True)}"{attrs}>{label_html}</a>', i)
                i = start = m.end()
                continue
        i += 1
    pieces.append(html.escape(text[start:], quote=False))
    formatted = _format_emphasis("".join(pieces))
    return _SPAN_RE.sub(lambda m: spans[int(m.group(1))], formatted)


def _format_emphasis(escaped: str) -> str:
    """Applies **bold** and *italic* on already HTML-escaped text."""
    # Bold first
    out = _BOLD_RE.sub(r"<strong>\1</strong>", escaped)
    # Italic: avoid matching ' * ' or '(*)' or '****'
    out = re.sub(
        r"(?<![A-Za-z0-9*])\*([^\s*](?:[^*]*?[^\s*])?)\*(?![A-Za-z0-9*])",
        r"<em>\1</em>",
        out,
    )
    return out


_LIST_RE = re.compile(r"^(\s*)(?:([-*])\s+|(\d+)\.\s+)(.*)$")
_CHAPTER_LINK_RE = re.compile(r"^\[([^\]]+)\]\(([0-9]{2}-[a-z0-9-]+)\.md\)$")


def _parse_list_item(line: str) -> tuple[int, bool, str] | None:
    m = _LIST_RE.match(line)
    if not m:
        return None
    indent = len(m.group(1)) // 2
    ordered = m.group(3) is not None
    return (indent, ordered, m.group(4).strip())


def _split_table_row(line: str) -> list[str]:
    trimmed = line.strip().strip("|")
    return [cell.strip() for cell in trimmed.split("|")]


def _is_table_sep(cells: list[str]) -> bool:
    return bool(cells) and all(re.fullmatch(r"[:\-\s]+", c) for c in cells)


def _callout_kind(text: str) -> tuple[str, str, str] | None:
    """Detects Tip / Pitfall callout prefixes used in Variance's guide."""
    checks = [
        ("tip", ("**Tip:**", "**Tip :**", "**Conseil :**", "**Conseil:**", "**Astuce :**")),
        (
            "pitfall",
            (
                "**Pitfall:**",
                "**Pitfall :**",
                "**Caution:**",
                "**Piège :**",
                "**Piège:**",
                "**Attention :**",
                "**Attention:**",
                "**Limite :**",
                "**Limit:**",
            ),
        ),
        ("note", ("**Note:**", "**Note :**", "**Remarque :**", "**Remarque:**")),
    ]
    stripped = text.strip()
    for kind, prefixes in checks:
        for pref in prefixes:
            if stripped.startswith(pref):
                label = pref.strip("*").rstrip(":").strip()
                body = stripped[len(pref) :].strip()
                return (kind, label, body)
    return None


@dataclass
class Section:
    level: int
    title: str
    slug: str


@dataclass
class SearchSnippet:
    section_title: str
    section_slug: str
    text: str


@dataclass
class RenderedMarkdown:
    title: str
    html: str
    sections: list[Section] = field(default_factory=list)
    word_count: int = 0
    snippets: list[SearchSnippet] = field(default_factory=list)


def render_guide_markdown(
    source: str,
    *,
    chapter_url_fn,
    skip_h1: bool = True,
    skip_contents_section: bool = False,
) -> RenderedMarkdown:
    """Renders a guide Markdown chapter to semantic HTML + TOC sections + search chunks."""
    lines = source.splitlines()
    n = len(lines)
    i = 0
    out: list[str] = []
    sections: list[Section] = []
    snippets: list[SearchSnippet] = []
    used_slugs: dict[str, int] = {}

    title = ""
    current_sec_title = ""
    current_sec_slug = ""
    current_chunk: list[str] = []
    skipping_contents = False

    def unique_slug(raw: str) -> str:
        base = slugify(raw)
        count = used_slugs.get(base, 0)
        used_slugs[base] = count + 1
        return base if count == 0 else f"{base}-{count + 1}"

    def flush_search_chunk() -> None:
        if current_chunk:
            joined = " ".join(current_chunk).strip()
            if joined:
                snippets.append(
                    SearchSnippet(
                        section_title=current_sec_title,
                        section_slug=current_sec_slug,
                        text=joined,
                    )
                )
            current_chunk.clear()

    def resolve_link(href: str) -> str:
        m = re.fullmatch(r"([0-9]{2}-[a-z0-9-]+)\.md", href)
        if m:
            return chapter_url_fn(m.group(1))
        return href

    para: list[str] = []

    def flush_para() -> None:
        if not para:
            return
        text = " ".join(para).strip()
        para.clear()
        if not text or skipping_contents:
            return
        m_link = _CHAPTER_LINK_RE.fullmatch(text)
        if m_link:
            label, slug = m_link.group(1), m_link.group(2)
            href = chapter_url_fn(slug)
            out.append(
                f'<p class="chapter-xref"><a href="{html.escape(href, quote=True)}">'
                f'{html.escape(label)} <span aria-hidden="true">&rarr;</span></a></p>'
            )
            return
        out.append(f"<p>{render_inline(text, resolve_link)}</p>")
        current_chunk.append(plain_text(text))

    while i < n:
        line = lines[i]
        stripped = line.strip()

        # Fenced code / formula block
        if stripped.startswith("```"):
            flush_para()
            lang_hint = stripped[3:].strip()
            code_lines: list[str] = []
            i += 1
            while i < n and not lines[i].lstrip().startswith("```"):
                code_lines.append(lines[i])
                i += 1
            i += 1
            if not skipping_contents:
                code_text = "\n".join(code_lines)
                cls = f' class="formula-block lang-{html.escape(lang_hint)}"' if lang_hint else ' class="formula-block"'
                out.append(f"<pre{cls}><code>{html.escape(code_text)}</code></pre>")
                current_chunk.append(code_text.replace("\n", " "))
            continue

        if not stripped:
            flush_para()
            i += 1
            continue

        # Headings
        hm = re.match(r"^(#{1,4})\s+(.*)$", stripped)
        if hm:
            flush_para()
            level = len(hm.group(1))
            raw_heading = hm.group(2).strip()
            clean_heading = plain_text(raw_heading)
            if level == 1 and not title:
                title = clean_heading
                if skip_h1:
                    i += 1
                    continue
            if level == 2 and skip_contents_section:
                lower = clean_heading.lower()
                if lower in ("contents", "sommaire", "table des matières"):
                    skipping_contents = True
                    i += 1
                    continue
                if skipping_contents:
                    skipping_contents = False
            if skipping_contents:
                i += 1
                continue
            slug = unique_slug(clean_heading)
            if level == 2:
                flush_search_chunk()
                current_sec_title = clean_heading
                current_sec_slug = slug
                sections.append(Section(level=2, title=clean_heading, slug=slug))
            elif level == 3:
                current_chunk.append(clean_heading)
            out.append(
                f'<h{level} id="{slug}">{render_inline(raw_heading, resolve_link)}'
                f'<a class="anchor-link" href="#{slug}" aria-label="Link to section">#</a>'
                f"</h{level}>"
            )
            i += 1
            continue

        # Horizontal rule
        if stripped in ("---", "***"):
            flush_para()
            if not skipping_contents:
                out.append("<hr>")
            i += 1
            continue

        # Markdown table
        if stripped.startswith("|"):
            flush_para()
            header = _split_table_row(stripped)
            rows: list[list[str]] = []
            i += 1
            while i < n and lines[i].strip().startswith("|"):
                cells = _split_table_row(lines[i])
                if not _is_table_sep(cells):
                    rows.append(cells)
                i += 1
            if not skipping_contents:
                ths = "".join(f"<th>{render_inline(c, resolve_link)}</th>" for c in header)
                body_rows = []
                for row in rows:
                    tds = "".join(f"<td>{render_inline(c, resolve_link)}</td>" for c in row)
                    body_rows.append(f"<tr>{tds}</tr>")
                    current_chunk.append(" ".join(plain_text(c) for c in row))
                out.append(
                    '<div class="table-wrap"><table class="doc-table">'
                    f"<thead><tr>{ths}</tr></thead>"
                    f'<tbody>{"".join(body_rows)}</tbody>'
                    "</table></div>"
                )
            continue

        # Blockquote / Callout
        if stripped.startswith(">"):
            flush_para()
            q_lines: list[str] = []
            while i < n and lines[i].strip().startswith(">"):
                q_lines.append(lines[i].strip().lstrip(">").strip())
                i += 1
            q_text = " ".join(q_lines).strip()
            if not skipping_contents:
                callout = _callout_kind(q_text)
                if callout:
                    kind, label, body = callout
                    out.append(
                        f'<aside class="callout callout-{kind}">'
                        f'<span class="callout-label">{html.escape(label)}</span>'
                        f"<p>{render_inline(body, resolve_link)}</p>"
                        "</aside>"
                    )
                else:
                    out.append(f"<blockquote><p>{render_inline(q_text, resolve_link)}</p></blockquote>")
                current_chunk.append(plain_text(q_text))
            continue

        # Lists (with nesting support)
        if _parse_list_item(line) is not None:
            flush_para()
            items: list[tuple[int, bool, str]] = []
            while i < n:
                cur = lines[i]
                if not cur.strip():
                    if i + 1 < n and _parse_list_item(lines[i + 1]) is not None:
                        i += 1
                        continue
                    break
                parsed = _parse_list_item(cur)
                if parsed is not None:
                    items.append(parsed)
                elif cur.startswith(" ") and items:
                    d, ord_flag, prev = items[-1]
                    items[-1] = (d, ord_flag, f"{prev} {cur.strip()}")
                else:
                    break
                i += 1
            if not skipping_contents:
                out.append(_render_list(items, resolve_link))
                for _, _, txt in items:
                    current_chunk.append(plain_text(txt))
            continue

        para.append(stripped)
        i += 1

    flush_para()
    flush_search_chunk()

    words = len(source.split())
    return RenderedMarkdown(
        title=title,
        html="\n".join(out),
        sections=sections,
        word_count=words,
        snippets=snippets,
    )


def _render_list(items: list[tuple[int, bool, str]], resolve_link) -> str:
    """Renders flat or 2-level nested lists cleanly into valid HTML."""
    parts: list[str] = []
    stack: list[tuple[int, str]] = []

    for depth, ordered, text in items:
        tag = "ol" if ordered else "ul"
        if not stack:
            parts.append(f"<{tag}>")
            stack.append((depth, tag))
            parts.append(f"<li>{render_inline(text, resolve_link)}")
        elif depth > stack[-1][0]:
            parts.append(f"<{tag}>")
            stack.append((depth, tag))
            parts.append(f"<li>{render_inline(text, resolve_link)}")
        else:
            while len(stack) > 1 and depth < stack[-1][0]:
                parts.append(f"</li></{stack.pop()[1]}>")
            if stack[-1][1] != tag:
                parts.append(f"</li></{stack.pop()[1]}>")
                parts.append(f"<{tag}>")
                stack.append((depth, tag))
                parts.append(f"<li>{render_inline(text, resolve_link)}")
            else:
                parts.append(f"</li><li>{render_inline(text, resolve_link)}")

    while stack:
        parts.append(f"</li></{stack.pop()[1]}>")
    return "".join(parts)
