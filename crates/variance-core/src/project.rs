//! Projects: the ordered collection of sheets, their links and families.

use crate::ids::SheetId;
use crate::sheet::{Sheet, SheetContent, SheetKind};
use crate::style::{ColorScheme, Highlight};
use crate::table::DataTable;
use crate::{CoreError, CoreResult, MAX_DATA_TABLES, MAX_LAYOUTS};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};

/// Metadata of a project.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectMeta {
    /// Program that created the file.
    pub created_by: String,
    /// Version that last saved the file.
    pub saved_by: String,
    /// Creation time (seconds since the Unix epoch).
    pub created: u64,
    /// Last modification time.
    pub modified: u64,
}

/// A script stored in the project.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ProjectScript {
    /// Name.
    pub name: String,
    /// Source code.
    pub source: String,
    /// Run automatically when the project is opened.
    pub run_on_open: bool,
    /// Run automatically when the project is closed.
    pub run_on_close: bool,
}

/// A file attached to a sheet and stored inside the project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    /// Sheet the file is attached to.
    pub sheet: SheetId,
    /// File name (with extension).
    pub name: String,
    /// Content (shared: the undo history keeps copies of the list of attachments without
    /// copying the files).
    #[serde(with = "crate::base64::serde_bytes")]
    pub data: std::sync::Arc<[u8]>,
}

/// A user-defined regression equation saved with the project.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UserEquation {
    /// Name.
    pub name: String,
    /// Equation text.
    pub source: String,
    /// Initial value rules: `parameter = expression` using XMIN, YMAX…
    pub initial_rules: Vec<(String, String)>,
}

/// A project.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Project {
    /// Metadata.
    pub meta: ProjectMeta,
    /// Sheets in navigator order (within each section).
    pub sheets: Vec<Sheet>,
    /// Next identifier to allocate.
    pub next_id: u64,
    /// Scripts.
    #[serde(default)]
    pub scripts: Vec<ProjectScript>,
    /// User equations.
    #[serde(default)]
    pub equations: Vec<UserEquation>,
    /// User color schemes.
    #[serde(default)]
    pub color_schemes: Vec<ColorScheme>,
    /// Files attached to sheets (e.g. audio notes).
    #[serde(default)]
    pub attachments: Vec<Attachment>,
}

impl Project {
    /// Empty project.
    pub fn new() -> Self {
        Self {
            meta: ProjectMeta {
                created_by: format!("{} {}", crate::APP_NAME, crate::APP_VERSION),
                ..Default::default()
            },
            next_id: 1,
            ..Default::default()
        }
    }

    /// Allocates a fresh identifier.
    pub fn allocate_id(&mut self) -> SheetId {
        let id = SheetId(self.next_id.max(1));
        self.next_id = id.0 + 1;
        id
    }

    /// Adds a sheet at the end of its section and returns its id.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Limit`] when the project already holds the largest number of data
    /// tables ([`MAX_DATA_TABLES`]) or of layouts ([`MAX_LAYOUTS`]) allowed.
    pub fn add_sheet(&mut self, name: &str, content: SheetContent) -> CoreResult<SheetId> {
        let kind = kind_of(&content);
        let count = self.sheets_of(kind).len();
        if kind == SheetKind::Data && count >= MAX_DATA_TABLES {
            return Err(CoreError::Limit(format!(
                "At most {MAX_DATA_TABLES} data tables per project"
            )));
        }
        if kind == SheetKind::Layout && count >= MAX_LAYOUTS {
            return Err(CoreError::Limit(format!("At most {MAX_LAYOUTS} layouts per project")));
        }
        let id = self.allocate_id();
        let name = self.unique_name(kind, name);
        self.sheets.push(Sheet {
            id,
            name,
            highlight: Highlight::default(),
            frozen: false,
            notes: Vec::new(),
            content,
        });
        Ok(id)
    }

    /// Inserts a complete sheet (used by undo and import); keeps its id.
    pub fn insert_sheet(&mut self, sheet: Sheet, index: Option<usize>) {
        self.next_id = self.next_id.max(sheet.id.0 + 1);
        match index {
            Some(i) if i <= self.sheets.len() => self.sheets.insert(i, sheet),
            _ => self.sheets.push(sheet),
        }
    }

    /// Returns a name not used by another sheet of the same section ("Data 1",
    /// "Data 2"…). A graph may share the name of its data table.
    pub fn unique_name(&self, kind: SheetKind, base: &str) -> String {
        let base = if base.trim().is_empty() { "Sheet" } else { base.trim() };
        let taken = |n: &str| self.sheets.iter().any(|s| s.kind() == kind && s.name == n);
        if !taken(base) {
            return base.to_string();
        }
        // "Data 3" is ("Data", 3); a name without a separate number ("IC50", "Control") is
        // the first of its series.
        let split = |name: &str| -> Option<(String, u64)> {
            let (stem, num) = name.rsplit_once(' ')?;
            let stem = stem.trim_end();
            (!stem.is_empty() && !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()))
                .then(|| Some((stem.to_string(), num.parse().ok()?)))
                .flatten()
        };
        let (stem, n) = split(base).unwrap_or_else(|| (base.to_string(), 1));
        // Numbers continue after the highest one in use, so that new sheets keep their order.
        let highest = self
            .sheets
            .iter()
            .filter(|s| s.kind() == kind)
            .filter_map(|s| split(&s.name).filter(|(st, _)| *st == stem).map(|(_, k)| k))
            .max()
            .unwrap_or(n)
            .max(n);
        #[expect(
            clippy::maybe_infinite_iter,
            reason = "the project holds finitely many sheets, so a free number exists"
        )]
        (highest.saturating_add(1)..)
            .map(|i| format!("{stem} {i}"))
            .find(|n| !taken(n))
            .unwrap_or_else(|| base.to_string())
    }

    /// Sheet by id.
    pub fn sheet(&self, id: SheetId) -> Option<&Sheet> {
        self.sheets.iter().find(|s| s.id == id)
    }

    /// Mutable sheet by id.
    pub fn sheet_mut(&mut self, id: SheetId) -> Option<&mut Sheet> {
        self.sheets.iter_mut().find(|s| s.id == id)
    }

    /// Sheet by id or error.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::SheetNotFound`] when no sheet has the identifier `id`.
    pub fn get(&self, id: SheetId) -> CoreResult<&Sheet> {
        self.sheet(id).ok_or(CoreError::SheetNotFound(id))
    }

    /// Index of a sheet in the sheet list.
    pub fn index_of(&self, id: SheetId) -> Option<usize> {
        self.sheets.iter().position(|s| s.id == id)
    }

    /// Ids of the sheets of a section, in order.
    pub fn sheets_of(&self, kind: SheetKind) -> Vec<SheetId> {
        self.sheets.iter().filter(|s| s.kind() == kind).map(|s| s.id).collect()
    }

    /// Data table of a data sheet, or the output table of a results sheet.
    pub fn table(&self, id: SheetId, output: Option<usize>) -> Option<&DataTable> {
        let s = self.sheet(id)?;
        match &s.content {
            SheetContent::Data(t) => Some(t),
            SheetContent::Results(r) => {
                r.book.as_ref()?.outputs.get(output.unwrap_or(0)).map(|o| &o.table)
            }
            _ => None,
        }
    }

    /// Sheets that reference `id` directly.
    pub fn dependents(&self, id: SheetId) -> Vec<SheetId> {
        let mut v: Vec<SheetId> = self
            .sheets
            .iter()
            .filter(|s| s.id != id && s.references().contains(&id))
            .map(|s| s.id)
            .collect();
        // A Monte Carlo analysis repeats an analysis of the same simulated data: it depends on
        // the analyses of these data too.
        if let Some(r) = self.sheet(id).and_then(Sheet::as_results)
            && r.analysis != "monte_carlo"
        {
            for s in &self.sheets {
                let mc = s
                    .as_results()
                    .is_some_and(|m| m.analysis == "monte_carlo" && m.input == r.input);
                if mc && s.id != id && !v.contains(&s.id) {
                    v.push(s.id);
                }
            }
        }
        v
    }

    /// All sheets that depend (transitively) on `id`, in dependency order.
    pub fn downstream(&self, id: SheetId) -> Vec<SheetId> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::from([id]);
        while let Some(cur) = queue.pop_front() {
            for d in self.dependents(cur) {
                if seen.insert(d) {
                    out.push(d);
                    queue.push_back(d);
                }
            }
        }
        out
    }

    /// The family of a sheet: every sheet connected to it by references.
    pub fn family(&self, id: SheetId) -> BTreeSet<SheetId> {
        let mut fam = BTreeSet::from([id]);
        let mut queue = VecDeque::from([id]);
        while let Some(cur) = queue.pop_front() {
            // A layout gathers graphs of several families: it belongs to each of them but
            // does not join them (unless the family is asked from the layout itself).
            let is_layout = self.sheet(cur).is_some_and(|s| s.kind() == SheetKind::Layout);
            if is_layout && cur != id {
                continue;
            }
            let mut linked: Vec<SheetId> = self.dependents(cur);
            if let Some(s) = self.sheet(cur) {
                linked.extend(s.references());
            }
            for l in linked {
                if self.sheet(l).is_some() && fam.insert(l) {
                    queue.push_back(l);
                }
            }
        }
        fam
    }

    /// Removes a sheet. Results whose input disappears become orphaned; graphs pointing to it
    /// are kept but render empty; layout items showing it are removed.
    pub fn remove_sheet(&mut self, id: SheetId) -> Option<Sheet> {
        let idx = self.index_of(id)?;
        let sheet = self.sheets.remove(idx);
        for s in &mut self.sheets {
            match &mut s.content {
                SheetContent::Results(r) if r.input == id => r.orphaned = true,
                SheetContent::Layout(l) => {
                    l.items.retain(|i| !i.is_linked() || i.graph != id);
                    l.annotations.retain(|a| !a.references_sheet(id));
                }
                SheetContent::Graph(g) => {
                    // Nothing keeps designating the deleted sheet (a later sheet could get
                    // its identifier in a merged project).
                    g.datasets.retain(|d| d.source != Some(id));
                    g.curves.retain(|c| c.results != id);
                    if g.pairwise.as_ref().is_some_and(|p| p.results == id) {
                        g.pairwise = None;
                    }
                    if g.letters.as_ref().is_some_and(|l| l.results == id) {
                        g.letters = None;
                    }
                    g.annotations.retain(|a| !a.references_sheet(id));
                }
                SheetContent::Info(i) if i.linked_table == Some(id) => i.linked_table = None,
                _ => {}
            }
        }
        // Files attached to the sheet go with it (undo brings them back).
        self.attachments.retain(|a| a.sheet != id);
        Some(sheet)
    }

    /// Moves a sheet up (`delta < 0`) or down within its section.
    pub fn move_sheet(&mut self, id: SheetId, delta: i32) {
        let Some(kind) = self.sheet(id).map(Sheet::kind) else { return };
        let ids = self.sheets_of(kind);
        let Some(pos) = ids.iter().position(|&i| i == id) else { return };
        let target = (pos as i32 + delta).clamp(0, ids.len() as i32 - 1) as usize;
        if target == pos {
            return;
        }
        let a = self.index_of(ids[pos]).unwrap_or(0);
        let b = self.index_of(ids[target]).unwrap_or(0);
        let sheet = self.sheets.remove(a);
        self.sheets.insert(b, sheet);
    }

    /// Previous/next sheet in navigator order (all sections), wrapping around.
    pub fn neighbor(&self, id: SheetId, forward: bool) -> Option<SheetId> {
        let order: Vec<SheetId> = SheetKind::ALL.iter().flat_map(|&k| self.sheets_of(k)).collect();
        let pos = order.iter().position(|&i| i == id)?;
        let n = order.len();
        Some(order[if forward { (pos + 1) % n } else { (pos + n - 1) % n }])
    }

    /// Info constant value from any info sheet.
    pub fn info_constant(&self, name: &str) -> Option<String> {
        self.sheets
            .iter()
            .filter_map(Sheet::as_info)
            .find_map(|i| i.constant(name).map(str::to_string))
    }
}

/// Kind of a sheet content.
fn kind_of(c: &SheetContent) -> SheetKind {
    match c {
        SheetContent::Data(_) => SheetKind::Data,
        SheetContent::Info(_) => SheetKind::Info,
        SheetContent::Results(_) => SheetKind::Results,
        SheetContent::Graph(_) => SheetKind::Graph,
        SheetContent::Layout(_) => SheetKind::Layout,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::GraphSpec;
    use crate::params::ParamSet;
    use crate::results::ResultsSheet;
    use crate::table::{TableKind, YFormat};

    #[test]
    fn families_and_removal() {
        let mut p = Project::new();
        let d = p
            .add_sheet(
                "Data 1",
                SheetContent::Data(DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 5)),
            )
            .unwrap();
        let r = p
            .add_sheet(
                "t test",
                SheetContent::Results(ResultsSheet::new("ttest", d, ParamSet::new())),
            )
            .unwrap();
        let g = p
            .add_sheet("Data 1", SheetContent::Graph(GraphSpec::new(d, TableKind::Column, &[0, 1])))
            .unwrap();
        let other = p
            .add_sheet(
                "Data 2",
                SheetContent::Data(DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 5)),
            )
            .unwrap();
        assert_eq!(p.sheet(g).unwrap().name, "Data 1");
        assert_eq!(p.sheet(other).unwrap().name, "Data 2");
        let fam = p.family(d);
        assert!(fam.contains(&r) && fam.contains(&g) && !fam.contains(&other));
        assert_eq!(p.downstream(d).len(), 2);
        p.remove_sheet(d);
        assert!(p.sheet(r).unwrap().as_results().unwrap().orphaned);
        assert_eq!(p.unique_name(SheetKind::Data, "Data 2"), "Data 3");
    }

    #[test]
    fn new_names_keep_the_name_and_continue_the_numbers() {
        let mut p = Project::new();
        let table =
            || SheetContent::Data(DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 5));
        for name in ["Experiment 2024", "IC50", "Data 1", "Data 3"] {
            p.add_sheet(name, table()).unwrap();
        }
        // Digits that belong to the name are kept.
        assert_eq!(p.unique_name(SheetKind::Data, "IC50"), "IC50 2");
        assert_eq!(p.unique_name(SheetKind::Data, "Experiment 2024"), "Experiment 2025");
        // After a deletion, new sheets come after the highest number (they stay in order).
        assert_eq!(p.unique_name(SheetKind::Data, "Data 1"), "Data 4");
        assert_eq!(p.unique_name(SheetKind::Data, "Data 10"), "Data 10");
        // Other sections are independent.
        assert_eq!(p.unique_name(SheetKind::Graph, "Data 1"), "Data 1");
    }
}
