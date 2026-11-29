//! Light markup of the notes of info sheets and detection of web links.
//!
//! | Markup | Effect |
//! |---|---|
//! | `<b>…</b>` | bold |
//! | `<i>…</i>` | italic |
//! | `<u>…</u>` | underline |
//! | `<sup>…</sup>` | superscript |
//! | `<sub>…</sub>` | subscript |
//! | `<size=14>…</size>` | size in points |
//! | `<color=#C00000>…</color>` | color |
//! | `<mono>…</mono>` | fixed-width font |
//!
//! Tags stay visible (dimmed) in the editor, so the notes remain plain text that any
//! program can read; printing, exports and Word/PowerPoint documents draw the styled text
//! without them. Anything that is not exactly one of these tags (`p<0.05`, `a <b`) is
//! ordinary text, and a closing tag without its opening tag is shown as typed.

use crate::style::Color;
use std::ops::Range;

/// Vertical position of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Script {
    /// On the baseline.
    #[default]
    Normal,
    /// Raised, smaller.
    Super,
    /// Lowered, smaller.
    Sub,
}

/// Style of a run, applied on top of the format of the whole notes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunStyle {
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
    /// Superscript or subscript.
    pub script: Script,
    /// Size in points (`None` = size of the notes).
    pub size: Option<f32>,
    /// Color (`None` = color of the notes).
    pub color: Option<Color>,
    /// Fixed-width font.
    pub mono: bool,
    /// Part of a web link.
    pub link: bool,
}

/// A piece of marked-up text: a byte range of the source.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    /// Visible text and its style.
    Text(Range<usize>, RunStyle),
    /// A markup tag, hidden when the notes are rendered.
    Tag(Range<usize>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tag {
    Bold,
    Italic,
    Underline,
    Super,
    Sub,
    Size(f32),
    Color(Color),
    Mono,
}

impl Tag {
    /// Whether both tags are of the same kind, whatever their values (a closing tag closes the last
    /// open tag of its kind).
    fn same_kind(self, other: Tag) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

/// Parses the tag starting at `text[0]` (`<`). Returns the tag, whether it closes, and
/// its length in bytes.
fn parse_tag(text: &str) -> Option<(Tag, bool, usize)> {
    let end = text.get(..text.len().min(24))?.find('>')?;
    let inner = &text[1..end];
    let (closing, body) = match inner.strip_prefix('/') {
        Some(b) => (true, b),
        None => (false, inner),
    };
    let lower = body.to_ascii_lowercase();
    let tag = match lower.as_str() {
        "b" => Tag::Bold,
        "i" => Tag::Italic,
        "u" => Tag::Underline,
        "sup" => Tag::Super,
        "sub" => Tag::Sub,
        "mono" => Tag::Mono,
        "size" if closing => Tag::Size(0.0),
        "color" if closing => Tag::Color(Color::BLACK),
        _ if !closing && lower.starts_with("size=") => {
            let v: f32 = lower[5..].trim().parse().ok()?;
            if !(1.0..=200.0).contains(&v) {
                return None;
            }
            Tag::Size(v)
        }
        _ if !closing && lower.starts_with("color=") => Tag::Color(Color::from_hex(&lower[6..])?),
        _ => return None,
    };
    Some((tag, closing, end + 1))
}

/// Style of the text inside the open tags `stack`, inner tags winning.
fn style_of(stack: &[Tag]) -> RunStyle {
    let mut s = RunStyle::default();
    for t in stack {
        match *t {
            Tag::Bold => s.bold = true,
            Tag::Italic => s.italic = true,
            Tag::Underline => s.underline = true,
            Tag::Super => s.script = Script::Super,
            Tag::Sub => s.script = Script::Sub,
            Tag::Size(v) => s.size = Some(v),
            Tag::Color(c) => s.color = Some(c),
            Tag::Mono => s.mono = true,
        }
    }
    s
}

/// Splits marked-up text into visible runs and tags. Web links are marked in the runs.
/// The pieces cover the whole text, in order.
pub fn parse(text: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut stack: Vec<Tag> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    let bytes = text.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<'
            && let Some((tag, closing, len)) = parse_tag(&text[i..])
        {
            let open = stack.iter().rposition(|t| t.same_kind(tag));
            if !closing || open.is_some() {
                if start < i {
                    pieces.push(Piece::Text(start..i, style_of(&stack)));
                }
                pieces.push(Piece::Tag(i..i + len));
                match (closing, open) {
                    (true, Some(k)) => {
                        stack.remove(k);
                    }
                    _ => stack.push(tag),
                }
                i += len;
                start = i;
                continue;
            }
        }
        i += 1;
    }
    if start < text.len() {
        pieces.push(Piece::Text(start..text.len(), style_of(&stack)));
    }
    mark_links(text, pieces)
}

/// Splits the text runs at the boundaries of web links and marks the links.
fn mark_links(text: &str, pieces: Vec<Piece>) -> Vec<Piece> {
    let links = find_links(text);
    if links.is_empty() {
        return pieces;
    }
    let mut out = Vec::with_capacity(pieces.len() + 2 * links.len());
    for p in pieces {
        let Piece::Text(r, style) = p else {
            out.push(p);
            continue;
        };
        let mut cut = vec![r.start];
        for l in &links {
            for b in [l.start, l.end] {
                if b > r.start && b < r.end {
                    cut.push(b);
                }
            }
        }
        cut.push(r.end);
        cut.sort_unstable();
        for w in cut.windows(2) {
            let link = links.iter().any(|l| l.start <= w[0] && w[1] <= l.end);
            out.push(Piece::Text(w[0]..w[1], RunStyle { link, ..style }));
        }
    }
    out
}

/// Text without the markup tags.
pub fn plain(text: &str) -> String {
    parse(text)
        .into_iter()
        .filter_map(|p| match p {
            Piece::Text(r, _) => Some(&text[r]),
            Piece::Tag(_) => None,
        })
        .collect()
}

/// Visible runs (text without tags, with its style), in order.
pub fn runs(text: &str) -> Vec<(String, RunStyle)> {
    parse(text)
        .into_iter()
        .filter_map(|p| match p {
            Piece::Text(r, s) => Some((text[r].to_string(), s)),
            Piece::Tag(_) => None,
        })
        .collect()
}

/// Encloses the byte range `sel` in `open`…`close`, or removes these tags when the range
/// is already enclosed in them. Returns the new text and the byte range of the content.
pub fn toggle(text: &str, sel: Range<usize>, open: &str, close: &str) -> (String, Range<usize>) {
    let (a, b) = (sel.start.min(text.len()), sel.end.min(text.len()));
    let before = &text[..a];
    let after = &text[b..];
    if before.ends_with(open) && after.starts_with(close) {
        let s = format!("{}{}{}", &before[..a - open.len()], &text[a..b], &after[close.len()..]);
        return (s, a - open.len()..b - open.len());
    }
    let inner = &text[a..b];
    if inner.starts_with(open) && inner.ends_with(close) && inner.len() >= open.len() + close.len()
    {
        let content = &inner[open.len()..inner.len() - close.len()];
        let s = format!("{before}{content}{after}");
        return (s, a..a + content.len());
    }
    let s = format!("{before}{open}{inner}{close}{after}");
    (s, a + open.len()..b + open.len())
}

// ------------------------------------------------------------------- web links

const SCHEMES: [&str; 6] = ["https://", "http://", "ftp://", "mailto:", "file:///", "www."];

/// Byte ranges of the web links of a text (`https://…`, `http://…`, `www.…`,
/// `mailto:…`, `ftp://…`, `file:///…`).
pub fn find_links(text: &str) -> Vec<Range<usize>> {
    let lower = text.to_ascii_lowercase();
    let bytes = text.as_bytes();
    let mut links = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let word_start = i == 0
            || bytes[i - 1].is_ascii_whitespace()
            || matches!(
                bytes[i - 1],
                b'(' | b'[' | b'{' | b'<' | b'>' | b'"' | b'\'' | b',' | b';'
            );
        let scheme =
            word_start.then(|| SCHEMES.iter().find(|s| lower[i..].starts_with(*s))).flatten();
        let Some(scheme) = scheme else {
            i += 1;
            continue;
        };
        let mut end = i + scheme.len();
        while end < bytes.len() {
            let c = bytes[end];
            if c.is_ascii_whitespace() || matches!(c, b'<' | b'>' | b'"') {
                break;
            }
            end += 1;
        }
        // Trailing punctuation belongs to the sentence, not to the address.
        while end > i + scheme.len() {
            let last = bytes[end - 1];
            let unbalanced = last == b')' && {
                let s = &text[i..end];
                s.matches('(').count() < s.matches(')').count()
            };
            if matches!(last, b'.' | b',' | b';' | b':' | b'!' | b'?' | b'\'' | b']' | b'}')
                || unbalanced
            {
                end -= 1;
            } else {
                break;
            }
        }
        if end > i + scheme.len() && text.is_char_boundary(end) {
            links.push(i..end);
            i = end;
        } else {
            i += scheme.len();
        }
    }
    links
}

/// The link at a byte position, if any.
pub fn link_at(text: &str, pos: usize) -> Option<&str> {
    find_links(text).into_iter().find(|r| r.start <= pos && pos <= r.end).map(|r| &text[r])
}

/// Whether the whole (trimmed) text is a web link.
pub fn is_link(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty() && find_links(t).first().is_some_and(|r| r.start == 0 && r.end == t.len())
}

/// Address to open for a link (`www.…` gets `https://`).
pub fn link_target(link: &str) -> String {
    let t = link.trim();
    if t.len() >= 4 && t[..4].eq_ignore_ascii_case("www.") {
        format!("https://{t}")
    } else {
        t.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(s: &str) -> Vec<(&str, RunStyle)> {
        parse(s)
            .into_iter()
            .filter_map(|p| match p {
                Piece::Text(r, st) => Some((&s[r], st)),
                Piece::Tag(_) => None,
            })
            .collect()
    }

    #[test]
    fn tags_styles_and_plain_text() {
        let s =
            "CO<sub>2</sub> is <b>very <i>high</i></b> <size=14><color=#FF0000>red</color></size>";
        let t = texts(s);
        assert_eq!(t[0].0, "CO");
        assert_eq!(t[1], ("2", RunStyle { script: Script::Sub, ..Default::default() }));
        assert!(t[3].1.bold && !t[3].1.italic);
        assert!(t[4].1.bold && t[4].1.italic);
        let red = t.iter().find(|x| x.0 == "red").unwrap().1;
        assert_eq!(red.size, Some(14.0));
        assert_eq!(red.color, Some(Color::rgb(255, 0, 0)));
        assert_eq!(plain(s), "CO2 is very high red");
    }

    #[test]
    fn non_tags_stay_text() {
        assert_eq!(plain("p<0.05 and a <b"), "p<0.05 and a <b");
        assert_eq!(plain("stray </b> tag"), "stray </b> tag");
        assert_eq!(plain("<size=abc>x"), "<size=abc>x");
        // An unclosed tag applies to the end.
        assert!(texts("<u>open")[0].1.underline);
    }

    #[test]
    fn toggling_tags() {
        let (s, r) = toggle("a bold word", 2..6, "<b>", "</b>");
        assert_eq!(s, "a <b>bold</b> word");
        assert_eq!(&s[r.clone()], "bold");
        let (back, r2) = toggle(&s, r, "<b>", "</b>");
        assert_eq!(back, "a bold word");
        assert_eq!(&back[r2], "bold");
        let (inner, _) = toggle("a <b>bold</b> word", 2..13, "<b>", "</b>");
        assert_eq!(inner, "a bold word");
    }

    #[test]
    fn links_are_found_and_trimmed() {
        let s = "See https://example.org/a_(b). Or www.test.fr, mailto:x@y.z and not-a-www.link";
        let found: Vec<&str> = find_links(s).into_iter().map(|r| &s[r]).collect();
        assert_eq!(found, vec!["https://example.org/a_(b)", "www.test.fr", "mailto:x@y.z"]);
        assert!(is_link(" https://example.org "));
        assert!(!is_link("visit https://example.org"));
        assert_eq!(link_target("www.test.fr"), "https://www.test.fr");
        assert_eq!(link_at(s, 6), Some("https://example.org/a_(b)"));
        let t = texts("go to <b>www.a.org</b> now");
        assert!(t.iter().any(|(x, st)| *x == "www.a.org" && st.link && st.bold));
    }
}
