//! Info sheets: named constants and free notes.
//!
//! The notes are plain text with the light markup of [`crate::markup`] (bold, italic,
//! scripts…); their typeface, size, indents, tab stops, line spacing and wrapping come
//! from [`NotesFormat`].

use crate::ids::SheetId;
use crate::style::Color;
use serde::{Deserialize, Serialize};

/// A named constant ("Experiment date", "Notebook reference"…).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InfoConstant {
    /// Name.
    pub name: String,
    /// Value (text; numbers are parsed when used).
    pub value: String,
}

/// Typeface of the notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NotesFont {
    /// Proportional sans-serif (Arial, metric-compatible with Helvetica).
    #[default]
    Proportional,
    /// Fixed width (Courier New, metric-compatible with Courier).
    Monospace,
}

impl NotesFont {
    /// Both typefaces.
    pub const ALL: [NotesFont; 2] = [NotesFont::Proportional, NotesFont::Monospace];

    /// Family name given to the renderers.
    pub fn family(self) -> &'static str {
        match self {
            NotesFont::Proportional => "Arial",
            NotesFont::Monospace => "Courier New",
        }
    }

    /// Name shown in the user interface.
    pub fn label(self) -> &'static str {
        match self {
            NotesFont::Proportional => "Arial (proportional)",
            NotesFont::Monospace => "Courier New (fixed width)",
        }
    }
}

/// Character and paragraph format of the notes (Format › Text Font… and Text Format…).
/// Distances are in inches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NotesFormat {
    /// Typeface.
    pub font: NotesFont,
    /// Size in points.
    pub size: f32,
    /// Text color.
    pub color: Color,
    /// Whole notes in bold.
    pub bold: bool,
    /// Whole notes in italic.
    pub italic: bool,
    /// Left indent of every line (inches).
    pub left_indent: f32,
    /// Additional indent of the first line of each paragraph (inches).
    pub paragraph_indent: f32,
    /// Right indent (inches).
    pub right_indent: f32,
    /// Distance between tab stops (inches).
    pub tab_spacing: f32,
    /// Line spacing (1 = single, 1.5, 2 = double).
    pub line_spacing: f32,
    /// Lines wrap at the right indent; otherwise a line ends only at a line break.
    pub wrap: bool,
}

impl Default for NotesFormat {
    fn default() -> Self {
        Self {
            font: NotesFont::Proportional,
            size: 11.0,
            color: Color::BLACK,
            bold: false,
            italic: false,
            left_indent: 0.0,
            paragraph_indent: 0.0,
            right_indent: 0.0,
            tab_spacing: 0.5,
            line_spacing: 1.0,
            wrap: true,
        }
    }
}

impl NotesFormat {
    /// Brings every value back into its valid range (values typed in the dialogs or read
    /// from a file).
    pub fn clamp(&mut self) {
        let fix = |v: f32, lo: f32, hi: f32, default: f32| {
            if v.is_finite() { v.clamp(lo, hi) } else { default }
        };
        self.size = fix(self.size, 4.0, 96.0, 11.0);
        self.left_indent = fix(self.left_indent, 0.0, 5.0, 0.0);
        self.paragraph_indent = fix(self.paragraph_indent, 0.0, 5.0, 0.0);
        self.right_indent = fix(self.right_indent, 0.0, 5.0, 0.0);
        self.tab_spacing = fix(self.tab_spacing, 0.05, 5.0, 0.5);
        self.line_spacing = fix(self.line_spacing, 0.5, 5.0, 1.0);
    }
}

/// An info sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InfoSheet {
    /// Constants.
    pub constants: Vec<InfoConstant>,
    /// Notes (text with the light markup of [`crate::markup`]).
    pub notes: String,
    /// Data table this sheet documents (`None` = whole project).
    #[serde(default)]
    pub linked_table: Option<SheetId>,
    /// Format of the notes.
    #[serde(default)]
    pub format: NotesFormat,
}

impl Default for InfoSheet {
    fn default() -> Self {
        let c = |n: &str| InfoConstant { name: n.into(), value: String::new() };
        Self {
            constants: vec![
                c("Study"),
                c("Date"),
                c("Investigator"),
                c("Method"),
                c("Lab notebook"),
            ],
            notes: String::new(),
            linked_table: None,
            format: NotesFormat::default(),
        }
    }
}

impl InfoSheet {
    /// Value of a constant by (case-insensitive) name.
    pub fn constant(&self, name: &str) -> Option<&str> {
        self.constants.iter().find(|c| c.name.eq_ignore_ascii_case(name)).map(|c| c.value.as_str())
    }

    /// Sets (or adds) a constant.
    pub fn set_constant(&mut self, name: &str, value: &str) {
        match self.constants.iter_mut().find(|c| c.name.eq_ignore_ascii_case(name)) {
            Some(c) => c.value = value.to_string(),
            None => self.constants.push(InfoConstant { name: name.into(), value: value.into() }),
        }
    }

    /// Adds imported constants (an existing constant of the same name takes the new
    /// value) and notes (after the existing notes, unless they are already there, so that
    /// importing a file again changes nothing). Returns the number of constants.
    pub fn merge(&mut self, constants: &[(String, String)], notes: Option<&str>) -> usize {
        for (name, value) in constants {
            self.set_constant(name, value);
        }
        if let Some(n) = notes.filter(|n| !n.trim().is_empty() && !self.notes.contains(n.trim())) {
            if !self.notes.trim().is_empty() {
                if !self.notes.ends_with('\n') {
                    self.notes.push('\n');
                }
                self.notes.push('\n');
            }
            self.notes.push_str(n.trim_end());
        }
        constants.len()
    }

    /// Moves the constants `rows` by `delta` rows (`isize::MIN` = to the top,
    /// `isize::MAX` = to the bottom). Returns the new positions of the moved rows.
    pub fn move_constants(&mut self, rows: &[usize], delta: isize) -> Vec<usize> {
        let n = self.constants.len();
        let mut rows: Vec<usize> = rows.iter().copied().filter(|&r| r < n).collect();
        rows.sort_unstable();
        rows.dedup();
        if rows.is_empty() {
            return rows;
        }
        let moved: Vec<InfoConstant> = rows.iter().map(|&r| self.constants[r].clone()).collect();
        for &r in rows.iter().rev() {
            self.constants.remove(r);
        }
        let first = rows[0] as isize;
        let at = match delta {
            isize::MIN => 0,
            isize::MAX => self.constants.len(),
            d => (first + d).clamp(0, self.constants.len() as isize) as usize,
        };
        for (k, c) in moved.into_iter().enumerate() {
            self.constants.insert(at + k, c);
        }
        (at..at + rows.len()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_and_move_constants() {
        let mut i = InfoSheet { notes: "First".into(), ..Default::default() };
        let n = i.merge(
            &[("Project".into(), "P1".into()), ("Lot".into(), "42".into())],
            Some("Second\n"),
        );
        assert_eq!(n, 2);
        assert_eq!(i.constant("project"), Some("P1"));
        assert_eq!(i.constants.last().unwrap().name, "Lot");
        assert_eq!(i.notes, "First\n\nSecond");
        i.merge(&[], Some("Second"));
        assert_eq!(i.notes, "First\n\nSecond");
        let last = i.constants.len() - 1;
        assert_eq!(i.move_constants(&[last], isize::MIN), vec![0]);
        assert_eq!(i.constants[0].name, "Lot");
        assert_eq!(i.move_constants(&[0, 1], 1), vec![1, 2]);
        assert_eq!(i.constants[1].name, "Lot");
        let end = i.constants.len() - 1;
        assert_eq!(i.move_constants(&[1], isize::MAX), vec![end]);
    }

    #[test]
    fn old_files_get_the_default_format() {
        let json = r#"{"constants":[],"notes":"x"}"#;
        let i: InfoSheet = serde_json::from_str(json).unwrap();
        assert_eq!(i.format, NotesFormat::default());
        let mut f = NotesFormat { size: 500.0, tab_spacing: f32::NAN, ..Default::default() };
        f.clamp();
        assert_eq!((f.size, f.tab_spacing), (96.0, 0.5));
    }
}
