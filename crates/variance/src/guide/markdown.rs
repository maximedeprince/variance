//! Minimal Markdown parser for the built-in user guide and statistics tutorial.

/// A block of a chapter.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// Title (`#`, `##`, `###`).
    Heading(u8, String),
    /// Paragraph.
    Paragraph(String),
    /// Standalone link to another guide chapter.
    ChapterLink { label: String, file: String },
    /// List items (depth, number for an ordered item, text).
    List(Vec<(usize, Option<String>, String)>),
    /// Code block (formulas).
    Code(String),
    /// Table: header and rows.
    Table(Vec<String>, Vec<Vec<String>>),
    /// Quote (tips and cautions).
    Quote(String),
    /// Horizontal rule.
    Rule,
}

fn list_item(line: &str) -> Option<(usize, Option<String>, String)> {
    let indent = line.len() - line.trim_start().len();
    let t = line.trim_start();
    if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
        return Some((indent / 2, None, rest.trim().to_string()));
    }
    let digits: String = t.chars().take_while(char::is_ascii_digit).collect();
    if !digits.is_empty()
        && let Some(rest) = t[digits.len()..].strip_prefix(". ")
    {
        return Some((indent / 2, Some(digits), rest.trim().to_string()));
    }
    None
}

/// Splits a pipe-delimited Markdown table row into trimmed cell strings.
fn table_cells(line: &str) -> Vec<String> {
    let t = line.trim().trim_start_matches('|').trim_end_matches('|');
    t.split('|').map(|c| c.trim().to_string()).collect()
}

/// Finishes a paragraph or a standalone link when a new block begins.
fn flush(para: &mut Vec<String>, blocks: &mut Vec<Block>) {
    if !para.is_empty() {
        let text = para.join(" ");
        let block = match chapter_link(&text) {
            Some((label, file)) => Block::ChapterLink { label: label.into(), file: file.into() },
            None => Block::Paragraph(text),
        };
        blocks.push(block);
        para.clear();
    }
}

/// Blocks of a Markdown text.
pub fn parse(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    let mut para: Vec<String> = Vec::new();
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim();
        if t.starts_with("```") {
            flush(&mut para, &mut blocks);
            let mut code = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code.push(lines[i]);
                i += 1;
            }
            blocks.push(Block::Code(code.join("\n")));
            i += 1;
            continue;
        }
        if t.is_empty() {
            flush(&mut para, &mut blocks);
            i += 1;
            continue;
        }
        if let Some(h) = ["### ", "## ", "# "].iter().find(|h| t.starts_with(**h)) {
            flush(&mut para, &mut blocks);
            blocks.push(Block::Heading(h.trim().len() as u8, t[h.len()..].trim().to_string()));
            i += 1;
            continue;
        }
        if t == "---" || t == "***" {
            flush(&mut para, &mut blocks);
            blocks.push(Block::Rule);
            i += 1;
            continue;
        }
        if t.starts_with('|') {
            flush(&mut para, &mut blocks);
            let header = table_cells(t);
            let mut rows = Vec::new();
            i += 1;
            while i < lines.len() && lines[i].trim().starts_with('|') {
                let cells = table_cells(lines[i]);
                // The separator line under the header.
                if !cells.iter().all(|c| c.chars().all(|ch| matches!(ch, '-' | ':' | ' '))) {
                    rows.push(cells);
                }
                i += 1;
            }
            blocks.push(Block::Table(header, rows));
            continue;
        }
        if t.starts_with('>') {
            flush(&mut para, &mut blocks);
            let mut quote = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('>') {
                quote.push(lines[i].trim().trim_start_matches('>').trim().to_string());
                i += 1;
            }
            blocks.push(Block::Quote(quote.join(" ")));
            continue;
        }
        if list_item(line).is_some() {
            flush(&mut para, &mut blocks);
            let mut items: Vec<(usize, Option<String>, String)> = Vec::new();
            while i < lines.len() {
                let l = lines[i];
                if l.trim().is_empty() {
                    // A blank line between items keeps the list going.
                    if lines.get(i + 1).is_some_and(|n| list_item(n).is_some()) {
                        i += 1;
                        continue;
                    }
                    break;
                }
                if let Some(item) = list_item(l) {
                    items.push(item);
                } else if l.starts_with(' ') && !items.is_empty() {
                    // Continuation of the previous item.
                    let last = items.len() - 1;
                    items[last].2.push(' ');
                    items[last].2.push_str(l.trim());
                } else {
                    break;
                }
                i += 1;
            }
            blocks.push(Block::List(items));
            continue;
        }
        para.push(t.to_string());
        i += 1;
    }
    flush(&mut para, &mut blocks);
    blocks
}

/// Recognizes standalone Markdown links to sibling guide files.
fn chapter_link(line: &str) -> Option<(&str, &str)> {
    let (label, destination) = line.strip_prefix('[')?.split_once("](")?;
    let file = destination.strip_suffix(".md)")?;
    (!label.is_empty()
        && !file.is_empty()
        && file
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'))
    .then_some((label, file))
}

/// Title of a chapter: its first heading.
pub(super) fn title_of(text: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map_or_else(|| "Guide".to_string(), |t| t.trim().to_string())
}

/// Text without its Markdown marks (search, table of contents).
pub(super) fn plain(s: &str) -> String {
    s.replace(['`', '*'], "")
}

/// The first letter in capitals.
pub(super) fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) if f.is_lowercase() => f.to_uppercase().chain(c).collect(),
        _ => s.to_string(),
    }
}

/// Kind of a highlighted paragraph (a Markdown quote).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Callout {
    /// "Conseil", "Tip": green.
    Tip,
    /// "Attention", "Caution": orange.
    Caution,
    /// Any other quote: accent color.
    Note,
}

/// Kind, label and text of a quote that starts with "**Conseil** :", "**Tip:**"…
pub(super) fn callout_parts(text: &str) -> (Callout, Option<String>, String) {
    if let Some((label, rest)) = text.strip_prefix("**").and_then(|r| r.split_once("**")) {
        let label = label.trim().trim_end_matches(':').trim();
        let kind = match label.to_lowercase().as_str() {
            "conseil" | "tip" | "astuce" | "remarque" | "note" => Some(Callout::Tip),
            "attention" | "caution" | "avertissement" | "warning" => Some(Callout::Caution),
            _ => None,
        };
        if let Some(kind) = kind {
            let body = rest.trim_start().trim_start_matches(':').trim_start();
            return (kind, Some(label.to_string()), capitalize(body));
        }
    }
    (Callout::Note, None, text.to_string())
}
