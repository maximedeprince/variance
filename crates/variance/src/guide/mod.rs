//! The guide (Help menu): user guide and statistics tutorial, in French and English.
//!
//! The chapters are the Markdown files of `docs/guide/fr` and `docs/guide/en`, built into
//! the program. This module reads the subset of Markdown they use (headings, paragraphs,
//! lists, tables, quotes, code blocks, bold, italics and code) and shows them in a reader:
//! a home page with a card per chapter, a table of contents that follows the reading, a
//! search across the whole guide (ignoring case and accents), a history (back and forward)
//! and a language switch.

mod blocks;
#[cfg(test)]
mod french_labels;
mod markdown;
mod pages;

pub use markdown::{Block, parse};
pub use pages::show;

use markdown::{capitalize, plain, title_of};
use std::sync::{Arc, OnceLock};

/// Language of the guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// French.
    Fr,
    /// English.
    En,
}

/// One chapter, in both languages.
pub struct Chapter {
    /// File name (without extension), the same in both languages.
    pub file: &'static str,
    /// French text.
    pub fr: &'static str,
    /// English text.
    pub en: &'static str,
}

impl Chapter {
    /// Returns the Markdown text of this chapter in `lang`.
    pub(super) fn text(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Fr => self.fr,
            Lang::En => self.en,
        }
    }
}

/// State of the guide window.
#[derive(Debug, Clone)]
pub struct GuideState {
    /// Language shown.
    pub lang: Lang,
    /// Chapter shown (index in [`chapters`]).
    pub chapter: usize,
    /// Section to bring into view (its title), once.
    pub target: Option<String>,
    /// Text searched.
    pub search: String,
    /// Chapters visited before the current one (Back history stack).
    pub(super) back: Vec<usize>,
    /// Chapters popped by Back navigation (Forward history stack).
    pub(super) forward: Vec<usize>,
    /// Show the top of the page (a chapter was just opened).
    pub(super) to_top: bool,
    /// Scroll offset to apply to bring `target` to the top of the viewport.
    pub(super) scroll_y: Option<f32>,
    /// Number of layout frames already attempted while locating `target`.
    pub(super) tries: u8,
    /// Section at the top of the page: the table of contents follows the reading.
    pub(super) reading: Option<String>,
    /// Last search: language, text and passages found.
    pub(super) found: Option<(Lang, String, Arc<Vec<Hit>>)>,
}

impl GuideState {
    /// The guide opened at the chapter whose file name starts with `file`.
    pub fn at(lang: Lang, file: &str) -> Self {
        let chapter = chapters().iter().position(|c| c.file.starts_with(file)).unwrap_or(0);
        Self {
            lang,
            chapter,
            target: None,
            search: String::new(),
            back: Vec::new(),
            forward: Vec::new(),
            to_top: true,
            scroll_y: None,
            tries: 0,
            reading: None,
            found: None,
        }
    }

    /// The guide described by `spec` (screenshots): `fr` or `en` and a chapter number
    /// (`17`), separated by `:`, then `#title` for a section or `?text` for a search.
    pub fn from_spec(lang: Lang, spec: &str) -> Self {
        let mut st = Self::at(lang, "00");
        let (head, tail) = spec.split_at(spec.find(['#', '?']).unwrap_or(spec.len()));
        for part in head.split(':') {
            if part == "fr" {
                st.lang = Lang::Fr;
            } else if part == "en" {
                st.lang = Lang::En;
            } else if !part.is_empty() {
                st.chapter = chapters().iter().position(|c| c.file.starts_with(part)).unwrap_or(0);
            }
        }
        if let Some(section) = tail.strip_prefix('#') {
            st.target = Some(section.to_string());
            st.to_top = false;
        } else if let Some(q) = tail.strip_prefix('?') {
            st.search = q.to_string();
        }
        st
    }

    /// Opens a chapter, at one of its sections or at its top.
    fn go(&mut self, chapter: usize, section: Option<String>) {
        if chapter != self.chapter {
            self.back.push(self.chapter);
            self.forward.clear();
            self.chapter = chapter;
            self.reading = None;
        }
        self.to_top = section.is_none();
        self.target = section;
        self.scroll_y = None;
        self.tries = 0;
        self.search.clear();
    }

    /// Navigates backward to the previous chapter in the history stack.
    fn go_back(&mut self) {
        if let Some(c) = self.back.pop() {
            self.forward.push(self.chapter);
            self.reopen(c);
        }
    }

    /// Navigates forward to the next chapter in the history stack.
    fn go_forward(&mut self) {
        if let Some(c) = self.forward.pop() {
            self.back.push(self.chapter);
            self.reopen(c);
        }
    }

    /// Switches to `chapter` at its top and resets search and section scroll state.
    fn reopen(&mut self, chapter: usize) {
        self.chapter = chapter;
        self.target = None;
        self.scroll_y = None;
        self.reading = None;
        self.to_top = true;
        self.search.clear();
    }

    /// Passages containing the text searched (searched once per text).
    pub(super) fn hits(&mut self) -> Arc<Vec<Hit>> {
        let q = self.search.trim().to_string();
        if let Some((lang, text, hits)) = &self.found
            && *lang == self.lang
            && *text == q
        {
            return hits.clone();
        }
        let hits = Arc::new(search(self.lang, &q));
        self.found = Some((self.lang, q, hits.clone()));
        hits
    }
}

// ================================================================ chapters
/// Every chapter of the guide, in order.
pub fn chapters() -> &'static [Chapter] {
    CHAPTERS
}

/// Embeds the French and English Markdown files of one guide chapter at compile time.
macro_rules! chapter {
    ($file:literal) => {
        Chapter {
            file: $file,
            fr: include_str!(concat!("../../../../docs/guide/fr/", $file, ".md")),
            en: include_str!(concat!("../../../../docs/guide/en/", $file, ".md")),
        }
    };
}

/// Complete ordered table of chapters compiled into the desktop binary.
static CHAPTERS: &[Chapter] = &[
    chapter!("00-index"),
    chapter!("01-getting-started"),
    chapter!("02-interface"),
    chapter!("03-data-tables"),
    chapter!("04-graphs"),
    chapter!("05-layouts-results-info"),
    chapter!("06-import-export-print"),
    chapter!("07-prism-transition"),
    chapter!("10-statistics-principles"),
    chapter!("11-choosing-a-test"),
    chapter!("12-data-processing"),
    chapter!("13-describing-and-exploring"),
    chapter!("14-comparing-groups"),
    chapter!("15-contingency-tables"),
    chapter!("16-correlation-regression"),
    chapter!("17-curve-fitting"),
    chapter!("18-survival"),
    chapter!("19-method-comparison-roc"),
    chapter!("20-multivariate"),
    chapter!("21-simulation"),
    chapter!("22-agreement-reliability"),
];

/// Parses the leading numeric prefix of a chapter filename (e.g., `17` from `"17-curve-fitting"`).
fn number(file: &str) -> u32 {
    file.split('-').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// Part of a chapter: 0 the home page, 1 the user guide, 2 the statistics tutorial.
fn part_of(file: &str) -> usize {
    match number(file) {
        0 => 0,
        1..=9 => 1,
        _ => 2,
    }
}

/// Selects the French or English string literal according to `lang`.
pub(super) fn tr(lang: Lang, fr: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Fr => fr,
        Lang::En => en,
    }
}

/// Returns the localized title of guide part `0` (home), `1` (user guide), or `2` (statistics).
pub(super) fn part_name(lang: Lang, part: usize) -> &'static str {
    match part {
        0 => tr(lang, "Accueil", "Home"),
        1 => tr(lang, "Guide de l'utilisateur", "User guide"),
        _ => tr(lang, "Tutoriel de statistiques", "Statistics tutorial"),
    }
}

/// Returns the localized one-sentence description shown under a part heading on the home page.
pub(super) fn part_blurb(lang: Lang, part: usize) -> &'static str {
    if part == 1 {
        tr(
            lang,
            "Le logiciel, tâche par tâche : saisir des données, faire des graphes, les mettre en page, importer, exporter et imprimer.",
            "The software, task by task: entering data, making graphs, laying them out, importing, exporting and printing.",
        )
    } else {
        tr(
            lang,
            "Chaque analyse : à quoi elle sert, ses hypothèses, les calculs effectués, un exemple recalculé et les pièges à éviter.",
            "Every analysis: what it is for, its assumptions, the calculations, a worked example and the pitfalls to avoid.",
        )
    }
}

/// Sections (`##`) of a chapter.
fn sections(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| l.strip_prefix("## ")).map(|s| s.trim().to_string()).collect()
}

/// What the reader shows of a chapter besides its text.
pub(super) struct Meta {
    /// Title, without Markdown marks.
    title: String,
    /// Part (see [`part_of`]).
    part: usize,
    /// Number within its part, from 1 (0 for the home page).
    number: usize,
    /// Reading time, in minutes.
    minutes: usize,
    /// Sections (`##`).
    sections: Vec<String>,
    /// Summary: the item of the contents of the home page.
    summary: String,
}

/// Returns lazily computed metadata for all chapters in `lang`.
pub(super) fn metas(lang: Lang) -> &'static [Meta] {
    static FR: OnceLock<Vec<Meta>> = OnceLock::new();
    static EN: OnceLock<Vec<Meta>> = OnceLock::new();
    match lang {
        Lang::Fr => FR.get_or_init(|| build_metas(Lang::Fr)),
        Lang::En => EN.get_or_init(|| build_metas(Lang::En)),
    }
}

/// Extracts titles, parts, reading times, headings, and home-page summaries for every chapter.
fn build_metas(lang: Lang) -> Vec<Meta> {
    let chs = chapters();
    let summaries = contents_summaries(chs[0].text(lang));
    let mut numbers = [0usize; 3];
    let mut k = 0;
    chs.iter()
        .map(|c| {
            let text = c.text(lang);
            let part = part_of(c.file);
            let (number, summary) = if part == 0 {
                (0, String::new())
            } else {
                numbers[part] += 1;
                k += 1;
                (numbers[part], summaries.get(k - 1).cloned().unwrap_or_default())
            };
            Meta {
                title: plain(&title_of(text)),
                part,
                number,
                minutes: ((text.split_whitespace().count() as f64 / 200.0).round() as usize).max(1),
                sections: sections(text),
                summary,
            }
        })
        .collect()
}

/// Returns whether `heading` is the table-of-contents section heading in French or English.
pub(super) fn is_contents(heading: &str) -> bool {
    matches!(heading, "Sommaire" | "Contents")
}

/// Summaries of the chapters: the items of the contents of the home page
/// ("**Title** : summary").
fn contents_summaries(index: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for b in parse(index) {
        match b {
            Block::Heading(2, t) => inside = is_contents(&t),
            Block::List(items) if inside => {
                for (depth, _, text) in items {
                    if depth == 0 {
                        let rest = text
                            .strip_prefix("**")
                            .and_then(|r| r.split_once("**"))
                            .map_or(text.as_str(), |(_, rest)| rest);
                        out.push(capitalize(rest.trim_start_matches([' ', ':']).trim()));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

// ================================================================ search
/// A passage found: chapter, section (the heading above it), extract and the place of the
/// text searched in the extract (in characters).
#[derive(Debug, Clone)]
pub(super) struct Hit {
    /// Chapter index inside [`chapters`].
    chapter: usize,
    /// Enclosing `##` section heading above the matched passage, if any.
    section: Option<String>,
    /// Short plain-text excerpt surrounding the match.
    extract: String,
    /// Character range of the matched query inside `extract`.
    at: std::ops::Range<usize>,
}

/// A character without case or accent (one character for one: the places stay the same).
fn fold(c: char) -> char {
    match c.to_lowercase().next().unwrap_or(c) {
        'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
        'ç' => 'c',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' | 'ì' => 'i',
        'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ÿ' => 'y',
        '’' => '\'',
        c => c,
    }
}

/// Passages of the guide containing `query`, ignoring case and accents.
fn search(lang: Lang, query: &str) -> Vec<Hit> {
    let q: Vec<char> = query.trim().chars().map(fold).collect();
    if q.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (ci, ch) in chapters().iter().enumerate() {
        let mut section: Option<String> = None;
        for line in ch.text(lang).lines() {
            if line.trim_start().starts_with("```") {
                continue;
            }
            if let Some(h) = line.strip_prefix("## ").or_else(|| line.strip_prefix("### ")) {
                section = Some(h.trim().to_string());
            }
            let text: Vec<char> = plain(line.trim_start_matches(['#', '>', '-', '|', ' ']))
                .chars()
                .map(|c| if c == '|' { '·' } else { c })
                .collect();
            if text.len() < q.len() {
                continue;
            }
            let folded: Vec<char> = text.iter().copied().map(fold).collect();
            let Some(at) = (0..=folded.len() - q.len()).find(|&i| folded[i..i + q.len()] == q[..])
            else {
                continue;
            };
            // An extract around the words found, starting at a word.
            let mut start = at.saturating_sub(48);
            if start > 0 {
                start = (start..at).find(|&i| text[i] == ' ').map_or(start, |i| i + 1);
            }
            let end = (at + q.len() + 110).min(text.len());
            let mut extract: String = text[start..end].iter().collect();
            let mut shift = 0;
            if start > 0 {
                extract.insert(0, '…');
                shift = 1;
            }
            if end < text.len() {
                extract.push('…');
            }
            let from = at - start + shift;
            out.push(Hit {
                chapter: ci,
                section: section.clone(),
                extract,
                at: from..from + q.len(),
            });
            if out.len() >= 80 {
                return out;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::markdown::{Callout, callout_parts};
    use super::*;

    #[test]
    fn markdown_blocks() {
        let text = "# Title\n\nA *paragraph* on\ntwo lines.\n\n## Section\n- one\n- two\n  continued\n1. first\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n> **Tip:** read it.\n\n```\nt = (m1 − m2) / SE\n```\n---\n";
        let b = parse(text);
        assert_eq!(b[0], Block::Heading(1, "Title".into()));
        assert_eq!(b[1], Block::Paragraph("A *paragraph* on two lines.".into()));
        assert_eq!(b[2], Block::Heading(2, "Section".into()));
        assert!(
            matches!(&b[3], Block::List(items) if items.len() == 3 && items[1].2 == "two continued")
        );
        assert!(matches!(&b[4], Block::Table(h, rows) if h.len() == 2 && rows.len() == 1));
        assert!(matches!(&b[5], Block::Quote(q) if q.starts_with("**Tip:**")));
        assert_eq!(b[6], Block::Code("t = (m1 − m2) / SE".into()));
        assert_eq!(b[7], Block::Rule);
    }

    #[test]
    fn every_chapter_exists_in_both_languages_with_a_title() {
        for c in chapters() {
            for lang in [Lang::Fr, Lang::En] {
                let t = c.text(lang);
                assert!(t.lines().any(|l| l.starts_with("# ")), "{} has a title", c.file);
                assert!(!parse(t).is_empty());
            }
        }
    }

    #[test]
    fn callouts_and_summaries() {
        let (k, label, body) = callout_parts("**Conseil** : la fenêtre d'accueil.");
        assert_eq!(
            (k, label.as_deref(), body.as_str()),
            (Callout::Tip, Some("Conseil"), "La fenêtre d'accueil.")
        );
        let (k, label, body) = callout_parts("**Caution:** **Bold** text");
        assert_eq!(
            (k, label.as_deref(), body.as_str()),
            (Callout::Caution, Some("Caution"), "**Bold** text")
        );
        assert_eq!(callout_parts("Plain quote").0, Callout::Note);
        // Every chapter has a summary and a number in its part, in both languages.
        for lang in [Lang::Fr, Lang::En] {
            let all = metas(lang);
            assert_eq!(contents_summaries(chapters()[0].text(lang)).len(), all.len() - 1);
            assert!(all.iter().skip(1).all(|m| !m.summary.is_empty() && m.number > 0));
            assert_eq!(all.iter().filter(|m| m.part == 1).count(), 7);
            assert_eq!(all.last().map(|m| m.number), Some(13));
        }
    }

    #[test]
    fn embedded_chapter_links_resolve_in_both_languages() {
        for chapter in chapters() {
            for lang in [Lang::Fr, Lang::En] {
                let blocks = parse(chapter.text(lang));
                if chapter.file == "01-getting-started" {
                    assert!(blocks.iter().any(|block| matches!(
                        block, Block::ChapterLink { file, .. } if file == "07-prism-transition"
                    )));
                }
                for block in blocks {
                    if let Block::ChapterLink { file, .. } = block {
                        assert!(chapters().iter().any(|target| target.file == file), "{file}");
                    }
                }
            }
        }
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let hits = search(Lang::Fr, "ECART-TYPE");
        assert!(!hits.is_empty());
        for h in hits.iter().take(5) {
            let found: String = h.extract.chars().skip(h.at.start).take(h.at.len()).collect();
            assert_eq!(found.chars().map(fold).collect::<String>(), "ecart-type");
        }
        assert!(search(Lang::En, "x").is_empty());
        let st = GuideState::from_spec(Lang::Fr, "en:17:?weights");
        assert_eq!(
            (st.lang, chapters()[st.chapter].file, st.search.as_str()),
            (Lang::En, "17-curve-fitting", "weights")
        );
    }
}
