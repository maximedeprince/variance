//! Reads the sources of the interface to check that no label is left without a French text.
//!
//! The check covers the texts written directly in a call (`tr("Copy")`, `item(ui, "Copy", …)`,
//! `ui.label("Copy")`); a text built elsewhere and passed in a variable escapes it.

use crate::i18n;
use std::path::Path;

/// Functions that translate the label they receive, and those that name an undoable action
/// (its name is translated in the Undo menu).
const TRANSLATING: &[&str] = &[
    "tr",
    "tr_args",
    "Confirm",
    "Message",
    "action_row",
    "action_row_with_tip",
    "add_object",
    "button",
    "check",
    "check_in_browser_notice",
    "color_button",
    "combo",
    "confirm",
    "dialog",
    "edit",
    "edit_current_graph",
    "edit_dataset",
    "edit_graph",
    "edit_graph_live",
    "edit_info",
    "edit_info_once",
    "edit_layout",
    "edit_layout_live",
    "edit_table",
    "empty_hint",
    "folder_row",
    "font_list",
    "form_row",
    "graph_item",
    "group",
    "item",
    "item_if",
    "item_row",
    "labeled",
    "large",
    "menu_button",
    "merge_project_sheets",
    "modify",
    "nav_rail_item",
    "new_row",
    "num",
    "opt_color",
    "palette_item",
    "palette_row",
    "plain",
    "plain_if",
    "primary_button",
    "primary_button_enabled",
    "push_annotation",
    "record",
    "secondary_button",
    "section",
    "section_header",
    "section_label",
    "setting",
    "show_message",
    "status",
    "submenu",
    "swatch",
    "swatch_item",
    "swatch_opt",
    "tool",
    "tool_on",
    "top_menu",
    "window",
];

/// Functions of the toolkit, which show the text they receive as it is.
const SHOWING: &[&str] = &[
    "add_filter",
    "checkbox",
    "collapsing",
    "heading",
    "hint_text",
    "label",
    "on_disabled_hover_text",
    "on_hover_text",
    "radio",
    "radio_value",
    "RichText::new",
    "selectable_label",
    "selectable_value",
    "selected_text",
    "small",
    "small_button",
    "strong",
    "toggle_value",
    "weak",
];

/// Texts shown as they are in both languages: names, samples, and words that French shares.
const SAME: &[&str] = &[
    "AaBbYyZz",
    "Angle",
    "Audio",
    "Auto",
    "CRLF (Windows / Excel)",
    "English",
    "Français",
    "Global",
    "Horizontal",
    "LF (Unix / macOS)",
    "Max",
    "Min",
    "Note",
    "Notes",
    "Python",
    "Variance",
    "Vertical",
    "Visible",
    "Y = Bottom + (Top - Bottom)*exp(-K*X)",
    "Zoom",
    "auto",
];

/// A text of the sources, with the call that receives it.
struct Literal {
    call: String,
    line: usize,
    text: String,
}

/// The text literals of a source file (up to its unit tests). A literal belongs to the call
/// directly around it, through blocks and tuples but not through closures.
fn literals(source: &str) -> Vec<Literal> {
    let source = source.split("#[cfg(test)]\nmod tests").next().unwrap_or_default();
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize| chars.get(i).copied().unwrap_or('\0');
    let mut found = Vec::new();
    // Open brackets, each with the name of its call (empty: none; see `Literal`).
    let mut open: Vec<String> = Vec::new();
    // The path just read (`RichText::new`), and the last sign that is not a space.
    let (mut name, mut last) = (String::new(), '\0');
    let (mut i, mut line) = (0, 1);
    while i < chars.len() {
        let c = at(i);
        match c {
            '\n' => line += 1,
            '/' if at(i + 1) == '/' => {
                while i < chars.len() && at(i) != '\n' {
                    i += 1;
                }
                continue;
            }
            // A sign ('x', '\n', '\u{b5}'), as opposed to a lifetime.
            '\'' if at(i + 1) == '\\' || at(i + 2) == '\'' => {
                i += if at(i + 1) == '\\' { 3 } else { 2 };
                while i < chars.len() && at(i) != '\'' {
                    i += 1;
                }
            }
            '"' => {
                let (start, mut text) = (line, String::new());
                i += 1;
                while i < chars.len() && at(i) != '"' {
                    match (at(i), at(i + 1)) {
                        ('\\', '\n') => {
                            // The text goes on at the first sign of the next line.
                            i += 1;
                            while at(i).is_whitespace() {
                                line += usize::from(at(i) == '\n');
                                i += 1;
                            }
                            continue;
                        }
                        ('\\', 'n') => text.push('\n'),
                        ('\\', 'u') => {
                            let end =
                                i + 3 + chars[i + 3..].iter().take_while(|&&c| c != '}').count();
                            let code: String = chars[i + 3..end].iter().collect();
                            let sign = u32::from_str_radix(&code, 16).ok().and_then(char::from_u32);
                            text.extend(sign);
                            i = end + 1;
                            continue;
                        }
                        ('\\', next) => text.push(next),
                        (sign, _) => {
                            line += usize::from(sign == '\n');
                            text.push(sign);
                        }
                    }
                    i += if at(i) == '\\' { 2 } else { 1 };
                }
                last = '"';
                let call = open.iter().rev().find(|call| !call.is_empty()).cloned();
                found.push(Literal { call: call.unwrap_or_default(), line: start, text });
            }
            '(' => open.push(std::mem::take(&mut name)),
            '[' | '{' => open.push(String::new()),
            ')' | ']' | '}' => {
                open.pop();
            }
            // The parameters of a closure end the texts of the call around it.
            '|' if matches!(last, '(' | ',') || name == "move" => {
                if let Some(call) = open.last_mut() {
                    *call = "closure".into();
                }
            }
            _ => {}
        }
        let in_name = |c: char| matches!(c, '_' | '!' | ':') || c.is_alphanumeric();
        if in_name(c) {
            if !in_name(last) || (i > 0 && at(i - 1).is_whitespace()) {
                name.clear();
            }
            name.push(c);
        } else if !c.is_whitespace() {
            name.clear();
        }
        if !c.is_whitespace() {
            last = c;
        }
        i += 1;
    }
    found
}

/// Whether `call` is one of `names`: the last part of its path, or its last two parts.
fn is_one_of(call: &str, names: &[&str]) -> bool {
    let short = call.rsplit("::").next().unwrap_or(call);
    names.contains(&short) || names.iter().any(|name| name.contains("::") && call.ends_with(name))
}

/// Whether a text has at least one word: neither an abbreviation nor the name of a key.
fn has_a_word(text: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic()).any(|word| {
        word.chars().count() >= 3
            && word.chars().any(char::is_lowercase)
            && !["Ctrl", "Shift", "Alt", "Space", "Del", "Esc", "PgUp", "PgDn"].contains(&word)
    })
}

/// Whether a text is an identifier or a file extension rather than a label.
fn is_identifier(text: &str) -> bool {
    text.chars().all(|c| c == '_' || c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// The Rust files of a folder and its subfolders.
fn rust_files(folder: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("folder of sources") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

#[test]
fn every_label_has_a_french_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    rust_files(&root.join("../variance-engine/src/session"), &mut files);
    files.push(root.join("../variance-engine/src/ops.rs"));
    i18n::set_french(true);
    let (mut read, mut missing) = (0, Vec::new());
    for file in files {
        let path = file.to_string_lossy().replace('\\', "/");
        // The guide holds its texts in both languages; the tests hold project content.
        if path.contains("/guide/") || path.ends_with("tests.rs") || path.contains("/i18n") {
            continue;
        }
        let source = std::fs::read_to_string(&file).expect("source file").replace("\r\n", "\n");
        for Literal { call, line, text } in literals(&source) {
            let label = text.trim_end_matches(':');
            let translated = is_one_of(&call, TRANSLATING);
            if !translated && !is_one_of(&call, SHOWING)
                || !has_a_word(label)
                || is_identifier(label) && !is_one_of(&call, &["tr"])
                || SAME.contains(&label)
            {
                continue;
            }
            read += 1;
            let known = [&*text, label].iter().any(|t| i18n::is_known(t) || i18n::tr(t) != **t);
            if !known || !translated {
                let why = if known { "without tr()" } else { "without a French text" };
                missing.push(format!("{path}:{line} {call}({text:?}) {why}"));
            }
        }
    }
    i18n::set_french(false);
    assert!(read > 1000, "only {read} labels read");
    assert!(missing.is_empty(), "{} labels:\n{}", missing.len(), missing.join("\n"));
}

#[test]
fn literals_belong_to_the_call_around_them() {
    let source = r#"
        // tr("comment")
        ui.label(tr("One \
                     line"));
        item(ui, if x == 'a' { "Two" } else { "Three" }, |ui| { run("four") });
        tr_args("Five \"{}\"", &[&format!("six")]);
    "#;
    let found: Vec<_> = literals(source).into_iter().map(|l| (l.call, l.line, l.text)).collect();
    let expected = [
        ("tr", 3, "One line"),
        ("item", 5, "Two"),
        ("item", 5, "Three"),
        ("run", 5, "four"),
        ("tr_args", 6, "Five \"{}\""),
        ("format!", 6, "six"),
    ];
    assert_eq!(found, expected.map(|(c, l, t)| (c.to_string(), l, t.to_string())));
}
