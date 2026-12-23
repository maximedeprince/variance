//! Checks that the French guide names the interface as it reads on a French screen.
//!
//! A bold text of a French chapter that is an English label of the dictionary, with another
//! French text, is a name the reader will not find in the app. Texts between quotes are not
//! checked: most of the English ones there are rows of the results tables.

use super::blocks::{Style, inline_job};
use super::{Block, chapters, parse};
use crate::i18n;
use crate::theme::{LIGHT, semibold};
use std::collections::HashSet;

/// Bold texts that keep their English on purpose, by chapter.
const KEPT: &[(&str, &str)] = &[
    // The way to the language menu, for a reader whose app is still in English.
    ("00-index", "View › Language"),
    ("01-getting-started", "View › Language"),
    ("02-interface", "View › Language"),
    // The French word « notes », which is also a key of the dictionary.
    ("02-interface", "notes"),
    ("05-layouts-results-info", "notes"),
    // The statistical quantity (standard error of the mean), not a choice of a list.
    ("10-statistics-principles", "SEM"),
    // Rows and answers of the results tables, which stay in English.
    ("14-comparing-groups", "Yes"),
    ("16-correlation-regression", "95% CI"),
    ("16-correlation-regression", "P value"),
];

/// The bold texts of a block, as the guide window shows them.
fn bold_texts(block: &Block) -> Vec<String> {
    let lines: Vec<&str> = match block {
        Block::Heading(_, text) | Block::Paragraph(text) | Block::Quote(text) => vec![text],
        Block::ChapterLink { label, .. } => vec![label],
        Block::List(items) => items.iter().map(|(_, _, text)| text.as_str()).collect(),
        Block::Table(header, rows) => {
            header.iter().chain(rows.iter().flatten()).map(String::as_str).collect()
        }
        Block::Code(_) | Block::Rule => Vec::new(),
    };
    let bold = semibold(1.0).family;
    let style = Style::body(&LIGHT);
    let mut found = Vec::new();
    for line in lines {
        let job = inline_job(line, &style, f32::INFINITY, None);
        // Italics inside a bold text cut it into several runs: they are one text.
        let mut run = String::new();
        for section in &job.sections {
            if section.format.font_id.family == bold {
                run.push_str(&job.text[section.byte_range.clone()]);
            } else if !run.is_empty() {
                found.push(std::mem::take(&mut run));
            }
        }
        if !run.is_empty() {
            found.push(run);
        }
    }
    found
}

/// Whether the screen shows something else than `label`, taken as an English label.
fn reads_otherwise_in_french(label: &str, french: &HashSet<&str>) -> bool {
    let label = label.trim_end_matches([' ', ':', '.']);
    !french.contains(label)
        && [label.to_string(), format!("{label}:")]
            .iter()
            .any(|english| i18n::tr(english).trim_end_matches([' ', ':']) != label)
}

#[test]
fn the_french_guide_names_the_interface_in_french() {
    // `texts` gives each entry as its English then its French.
    let french: HashSet<&str> = i18n::texts()
        .skip(1)
        .step_by(2)
        .map(|text| text.trim_end_matches([' ', ':', '.']))
        .collect();
    i18n::set_french(true);
    let (mut read, mut wrong, mut kept) = (0, Vec::new(), HashSet::new());
    for chapter in chapters() {
        for text in parse(chapter.fr).iter().flat_map(bold_texts) {
            read += 1;
            // A path (« File › Open ») is checked step by step.
            if !text.split('›').any(|step| reads_otherwise_in_french(step.trim(), &french)) {
                continue;
            }
            match KEPT.iter().find(|(file, label)| *file == chapter.file && *label == text) {
                Some(entry) => {
                    kept.insert(*entry);
                }
                None => wrong.push(format!("{}: **{text}**", chapter.file)),
            }
        }
    }
    i18n::set_french(false);
    assert!(read > 4000, "only {read} bold texts read");
    assert!(wrong.is_empty(), "{} English labels:\n{}", wrong.len(), wrong.join("\n"));
    let unused: Vec<_> = KEPT.iter().filter(|entry| !kept.contains(*entry)).collect();
    assert!(unused.is_empty(), "exceptions no longer needed: {unused:?}");
}
