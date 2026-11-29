//! Multi-level undo/redo based on sheet snapshots.
//!
//! An operation is recorded as a [`Transaction`]: before modifying a sheet the caller
//! "touches" it (a copy is kept); at commit the new state of every touched sheet and the
//! sheet order are captured, as well as the lists the project keeps outside its sheets
//! (scripts, equations, color schemes, attached files) when the operation changed them.
//! Undo restores the previous states; derived data (results) is recomputed by the caller
//! afterwards.

use crate::ids::SheetId;
use crate::project::{Attachment, Project, ProjectScript, UserEquation};
use crate::sheet::Sheet;
use crate::style::ColorScheme;
use std::collections::BTreeMap;

/// Lists of the project kept outside its sheets. A copy is cheap: they are short, and the
/// content of attached files is shared.
#[derive(Debug, Clone, PartialEq)]
struct Lists {
    scripts: Vec<ProjectScript>,
    equations: Vec<UserEquation>,
    color_schemes: Vec<ColorScheme>,
    attachments: Vec<Attachment>,
}

impl Lists {
    /// Copies the lists of `project`.
    fn of(project: &Project) -> Self {
        Self {
            scripts: project.scripts.clone(),
            equations: project.equations.clone(),
            color_schemes: project.color_schemes.clone(),
            attachments: project.attachments.clone(),
        }
    }

    /// Puts the lists back into `project`.
    fn restore(&self, project: &mut Project) {
        project.scripts = self.scripts.clone();
        project.equations = self.equations.clone();
        project.color_schemes = self.color_schemes.clone();
        project.attachments = self.attachments.clone();
    }
}

/// Lists before and after an operation that changed them.
type ListChange = Box<(Lists, Lists)>;

/// Combines the list changes of two consecutive operations.
fn combine(first: Option<ListChange>, second: Option<ListChange>) -> Option<ListChange> {
    match (first, second) {
        (Some(a), Some(b)) => Some(Box::new((a.0, b.1))),
        (a, b) => a.or(b),
    }
    .filter(|c| c.0 != c.1)
}

/// The state of one sheet before and after an operation (`None`: the sheet did not exist).
#[derive(Debug, Clone)]
struct Change {
    id: SheetId,
    before: Option<Sheet>,
    after: Option<Sheet>,
}

/// A committed, undoable operation.
#[derive(Debug, Clone)]
pub struct UndoEntry {
    /// Description ("Edit cell", "Delete sheet"…).
    pub label: String,
    changes: Vec<Change>,
    order_before: Vec<SheetId>,
    order_after: Vec<SheetId>,
    lists: Option<ListChange>,
}

/// An operation being recorded.
#[derive(Debug, Clone)]
pub struct Transaction {
    label: String,
    before: BTreeMap<SheetId, Option<Sheet>>,
    order_before: Vec<SheetId>,
    lists_before: Lists,
}

impl Transaction {
    /// Starts recording.
    pub fn begin(project: &Project, label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            before: BTreeMap::new(),
            order_before: project.sheets.iter().map(|s| s.id).collect(),
            lists_before: Lists::of(project),
        }
    }

    /// Records the current state of a sheet before it is modified (or created: a missing
    /// sheet is recorded as absent).
    pub fn touch(&mut self, project: &Project, id: SheetId) {
        self.before.entry(id).or_insert_with(|| project.sheet(id).cloned());
    }

    /// Ids touched so far.
    pub fn touched(&self) -> Vec<SheetId> {
        self.before.keys().copied().collect()
    }

    /// Finishes the transaction.
    pub fn commit(self, project: &Project) -> Option<UndoEntry> {
        let order_after: Vec<SheetId> = project.sheets.iter().map(|s| s.id).collect();
        let changes: Vec<Change> = self
            .before
            .into_iter()
            .map(|(id, before)| Change { id, before, after: project.sheet(id).cloned() })
            .filter(|c| c.before != c.after)
            .collect();
        let lists_after = Lists::of(project);
        let lists =
            (lists_after != self.lists_before).then(|| Box::new((self.lists_before, lists_after)));
        if changes.is_empty() && order_after == self.order_before && lists.is_none() {
            return None;
        }
        Some(UndoEntry {
            label: self.label,
            changes,
            order_before: self.order_before,
            order_after,
            lists,
        })
    }
}

/// Undo and redo stacks.
#[derive(Debug, Clone)]
pub struct UndoStack {
    undo: Vec<UndoEntry>,
    redo: Vec<UndoEntry>,
    limit: usize,
    /// Entries pushed since the creation of the stack (marks for [`UndoStack::squash`]).
    pushed: u64,
}

impl Default for UndoStack {
    fn default() -> Self {
        Self { undo: Vec::new(), redo: Vec::new(), limit: 100, pushed: 0 }
    }
}

impl UndoStack {
    /// Records a committed entry (clears the redo stack).
    pub fn push(&mut self, entry: UndoEntry) {
        self.pushed += 1;
        self.undo.push(entry);
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Merges `entry` into the last recorded entry when both have the same label and
    /// changed the same sheets, so that continuous editing (typing in a text field,
    /// dragging a slider) forms a single undo step. The merged entry keeps the oldest
    /// "before" states and takes the newest "after" states; it disappears when the edits
    /// cancel out. Gives `entry` back, leaving the stacks untouched, when it cannot merge.
    ///
    /// # Errors
    ///
    /// Returns `entry` unchanged when it cannot be merged: there is no entry to merge into, or the
    /// last one has another label or changed other sheets.
    pub fn merge_into_last(&mut self, entry: UndoEntry) -> Result<(), UndoEntry> {
        let Some(last) = self.undo.last_mut() else { return Err(entry) };
        let same = last.label == entry.label
            && last.changes.len() == entry.changes.len()
            && last.changes.iter().zip(&entry.changes).all(|(a, b)| a.id == b.id);
        if !same {
            return Err(entry);
        }
        for (a, b) in last.changes.iter_mut().zip(entry.changes) {
            a.after = b.after;
        }
        last.order_after = entry.order_after;
        last.lists = combine(last.lists.take(), entry.lists);
        if last.changes.iter().all(|c| c.before == c.after)
            && last.order_before == last.order_after
            && last.lists.is_none()
        {
            self.undo.pop();
        }
        self.redo.clear();
        Ok(())
    }

    /// Whether undo is possible.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether redo is possible.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Label of the next undo.
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|e| e.label.as_str())
    }

    /// Label of the next redo.
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|e| e.label.as_str())
    }

    /// Undoes the last entry; returns the ids of the restored sheets.
    pub fn undo(&mut self, project: &mut Project) -> Option<Vec<SheetId>> {
        let entry = self.undo.pop()?;
        let ids = apply(project, &entry, true);
        self.redo.push(entry);
        Some(ids)
    }

    /// Redoes the last undone entry.
    pub fn redo(&mut self, project: &mut Project) -> Option<Vec<SheetId>> {
        let entry = self.redo.pop()?;
        let ids = apply(project, &entry, false);
        self.undo.push(entry);
        Some(ids)
    }

    /// Mark of the current position, for [`UndoStack::squash`].
    pub fn mark(&self) -> u64 {
        self.pushed
    }

    /// Combines the entries pushed since `mark` into a single step named `label`: an
    /// operation made of several recorded edits (an analysis with its graph and curves) is
    /// undone at once.
    pub fn squash(&mut self, mark: u64, label: &str) {
        let n = (self.pushed.saturating_sub(mark) as usize).min(self.undo.len());
        if n == 0 {
            return;
        }
        let tail: Vec<UndoEntry> = self.undo.split_off(self.undo.len() - n);
        let order_before = tail[0].order_before.clone();
        let order_after = tail[n - 1].order_after.clone();
        let mut changes: Vec<Change> = Vec::new();
        let mut lists: Option<ListChange> = None;
        for e in tail {
            lists = combine(lists, e.lists);
            for c in e.changes {
                match changes.iter_mut().find(|x| x.id == c.id) {
                    Some(x) => x.after = c.after,
                    None => changes.push(c),
                }
            }
        }
        changes.retain(|c| c.before != c.after);
        self.undo.push(UndoEntry {
            label: label.to_string(),
            changes,
            order_before,
            order_after,
            lists,
        });
        // The entries since `mark` now count as one: a squash that contains another one (an
        // analysis added within a larger operation) takes exactly its own entries.
        self.pushed = mark + 1;
    }

    /// Clears both stacks.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

/// Undoes (`backwards`) or redoes an entry; returns the sheets it changed.
fn apply(project: &mut Project, entry: &UndoEntry, backwards: bool) -> Vec<SheetId> {
    for c in &entry.changes {
        let state = if backwards { &c.before } else { &c.after };
        match state {
            Some(sheet) => match project.sheet_mut(c.id) {
                Some(s) => *s = sheet.clone(),
                None => project.insert_sheet(sheet.clone(), None),
            },
            None => {
                if let Some(i) = project.index_of(c.id) {
                    project.sheets.remove(i);
                }
            }
        }
    }
    let order = if backwards { &entry.order_before } else { &entry.order_after };
    project.sheets.sort_by_key(|s| order.iter().position(|&i| i == s.id).unwrap_or(usize::MAX));
    if let Some(lists) = &entry.lists {
        let (before, after) = &**lists;
        if backwards { before } else { after }.restore(project);
    }
    entry.changes.iter().map(|c| c.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::SheetContent;
    use crate::style::Highlight;
    use crate::table::{DataTable, GridCol, TableKind, YFormat};

    #[test]
    fn undo_redo_edit_and_create() {
        let mut p = Project::new();
        let mut stack = UndoStack::default();
        let mut tx = Transaction::begin(&p, "New table");
        let id = p.allocate_id();
        tx.touch(&p, id);
        p.insert_sheet(
            Sheet {
                id,
                name: "Data 1".into(),
                highlight: Highlight::default(),
                frozen: false,
                notes: vec![],
                content: SheetContent::Data(DataTable::new(
                    TableKind::Column,
                    YFormat::Replicates,
                    1,
                    1,
                    3,
                )),
            },
            None,
        );
        stack.push(tx.commit(&p).unwrap());
        let mut tx = Transaction::begin(&p, "Edit");
        tx.touch(&p, id);
        p.sheet_mut(id).unwrap().as_table_mut().unwrap().set_text(GridCol::Y(0, 0), 0, "42");
        stack.push(tx.commit(&p).unwrap());
        assert_eq!(stack.undo_label(), Some("Edit"));
        stack.undo(&mut p);
        assert_eq!(p.sheet(id).unwrap().as_table().unwrap().value(0, 0, 0), None);
        stack.undo(&mut p);
        assert!(p.sheet(id).is_none());
        stack.redo(&mut p);
        stack.redo(&mut p);
        assert_eq!(p.sheet(id).unwrap().as_table().unwrap().value(0, 0, 0), Some(42.0));
    }

    #[test]
    fn continuous_edits_merge_into_one_step() {
        let mut p = Project::new();
        let id = p
            .add_sheet(
                "Data 1",
                SheetContent::Data(DataTable::new(TableKind::Column, YFormat::Replicates, 1, 1, 3)),
            )
            .unwrap();
        let mut stack = UndoStack::default();
        let edit = |p: &mut Project, text: &str| {
            let mut tx = Transaction::begin(p, "Typing");
            tx.touch(p, id);
            p.sheet_mut(id).unwrap().as_table_mut().unwrap().set_text(GridCol::Y(0, 0), 0, text);
            tx.commit(p).unwrap()
        };
        let first = edit(&mut p, "4");
        stack.push(first);
        for text in ["42", "421"] {
            let e = edit(&mut p, text);
            assert!(stack.merge_into_last(e).is_ok());
        }
        stack.undo(&mut p);
        assert_eq!(p.sheet(id).unwrap().as_table().unwrap().value(0, 0, 0), None);
        assert!(!stack.can_undo());
        stack.redo(&mut p);
        assert_eq!(p.sheet(id).unwrap().as_table().unwrap().value(0, 0, 0), Some(421.0));
        // A different operation does not merge; edits that cancel out leave no step.
        let mut tx = Transaction::begin(&p, "Other");
        tx.touch(&p, id);
        p.sheet_mut(id).unwrap().name = "Renamed".into();
        assert!(stack.merge_into_last(tx.commit(&p).unwrap()).is_err());
        let mut tx = Transaction::begin(&p, "Typing");
        tx.touch(&p, id);
        p.sheet_mut(id).unwrap().as_table_mut().unwrap().set_text(GridCol::Y(0, 0), 0, "7");
        stack.push(tx.commit(&p).unwrap());
        let back = edit(&mut p, "421");
        assert!(stack.merge_into_last(back).is_ok());
        // Only the first step remains.
        stack.undo(&mut p);
        assert!(!stack.can_undo());
    }

    #[test]
    fn lists_of_the_project_are_undone() {
        let mut p = Project::new();
        let mut stack = UndoStack::default();
        let tx = Transaction::begin(&p, "Store script");
        p.scripts.push(ProjectScript {
            name: "S".into(),
            source: "x".into(),
            ..Default::default()
        });
        stack.push(tx.commit(&p).expect("a change of the scripts is recorded"));
        let tx = Transaction::begin(&p, "Attach file");
        p.attachments.push(Attachment {
            sheet: SheetId(1),
            name: "a.wav".into(),
            data: vec![1, 2, 3].into(),
        });
        stack.push(tx.commit(&p).unwrap());
        stack.undo(&mut p);
        assert!(p.attachments.is_empty());
        assert_eq!(p.scripts.len(), 1);
        stack.undo(&mut p);
        assert!(p.scripts.is_empty());
        stack.redo(&mut p);
        stack.redo(&mut p);
        assert_eq!(p.scripts.len(), 1);
        assert_eq!(&*p.attachments[0].data, &[1, 2, 3]);
        // Several operations made one step undo their lists at once.
        let mark = stack.mark();
        for name in ["A", "B"] {
            let tx = Transaction::begin(&p, "Edit palettes");
            p.color_schemes.push(ColorScheme {
                name: name.into(),
                colors: vec![],
                background: crate::style::Color::WHITE,
                foreground: crate::style::Color::BLACK,
            });
            stack.push(tx.commit(&p).unwrap());
        }
        stack.squash(mark, "Define color schemes");
        stack.undo(&mut p);
        assert!(p.color_schemes.is_empty());
        assert_eq!(p.scripts.len(), 1);
        // An operation that changes nothing is not recorded.
        let tx = Transaction::begin(&p, "Nothing");
        assert!(tx.commit(&p).is_none());
    }

    #[test]
    fn a_squash_inside_another_takes_only_its_own_steps() {
        let mut p = Project::new();
        let id = p
            .add_sheet(
                "Data 1",
                SheetContent::Data(DataTable::new(TableKind::Column, YFormat::Replicates, 1, 1, 3)),
            )
            .unwrap();
        let mut stack = UndoStack::default();
        let edit = |p: &mut Project, stack: &mut UndoStack, text: &str| {
            let mut tx = Transaction::begin(p, "Edit");
            tx.touch(p, id);
            p.sheet_mut(id).unwrap().as_table_mut().unwrap().set_text(GridCol::Y(0, 0), 0, text);
            stack.push(tx.commit(p).unwrap());
        };
        edit(&mut p, &mut stack, "1");
        let outer = stack.mark();
        edit(&mut p, &mut stack, "2");
        let inner = stack.mark();
        edit(&mut p, &mut stack, "3");
        edit(&mut p, &mut stack, "4");
        stack.squash(inner, "Inner");
        stack.squash(outer, "Outer");
        // One step undoes 2, 3 and 4; the first edit stays a step of its own.
        assert_eq!(stack.undo_label(), Some("Outer"));
        stack.undo(&mut p);
        assert_eq!(p.sheet(id).unwrap().as_table().unwrap().value(0, 0, 0), Some(1.0));
        assert!(stack.can_undo());
        stack.undo(&mut p);
        assert!(!stack.can_undo());
    }
}
