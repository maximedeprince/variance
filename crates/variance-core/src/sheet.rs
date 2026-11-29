//! Sheets and their content.

use crate::graph::GraphSpec;
use crate::ids::SheetId;
use crate::info::InfoSheet;
use crate::layout::LayoutSpec;
use crate::results::ResultsSheet;
use crate::style::Highlight;
use crate::table::DataTable;
use serde::{Deserialize, Serialize};

/// Section of the navigator a sheet belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SheetKind {
    /// Data tables.
    Data,
    /// Info sheets.
    Info,
    /// Results.
    Results,
    /// Graphs.
    Graph,
    /// Layouts.
    Layout,
}

impl SheetKind {
    /// All sections in navigator order.
    pub const ALL: [SheetKind; 5] =
        [SheetKind::Data, SheetKind::Info, SheetKind::Results, SheetKind::Graph, SheetKind::Layout];

    /// Section title.
    pub fn section(self) -> &'static str {
        match self {
            SheetKind::Data => "Tables",
            SheetKind::Info => "Notes",
            SheetKind::Results => "Results",
            SheetKind::Graph => "Graphs",
            SheetKind::Layout => "Layouts",
        }
    }

    /// Script letter used by `GoTo` (D, I, R, G, L).
    pub fn letter(self) -> char {
        match self {
            SheetKind::Data => 'D',
            SheetKind::Info => 'I',
            SheetKind::Results => 'R',
            SheetKind::Graph => 'G',
            SheetKind::Layout => 'L',
        }
    }
}

/// Color of a floating note.
pub type NoteColor = Highlight;

/// A floating (sticky) note attached to a sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloatingNote {
    /// Text.
    pub text: String,
    /// Color.
    pub color: NoteColor,
    /// Position (points, relative to the sheet view).
    pub x: f32,
    /// Position.
    pub y: f32,
    /// Minimized.
    pub minimized: bool,
}

/// Content of a sheet.
// Graph specifications are much larger than the other variants; boxing them would only add
// an indirection, since a project holds few sheets and they are rarely moved.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SheetContent {
    /// Data table.
    Data(DataTable),
    /// Info sheet.
    Info(InfoSheet),
    /// Results sheet.
    Results(ResultsSheet),
    /// Graph.
    Graph(GraphSpec),
    /// Layout.
    Layout(LayoutSpec),
}

/// A sheet of a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    /// Identifier.
    pub id: SheetId,
    /// Name shown in the navigator.
    pub name: String,
    /// Highlight color in the navigator.
    #[serde(default)]
    pub highlight: Highlight,
    /// Frozen sheets cannot be edited.
    #[serde(default)]
    pub frozen: bool,
    /// Floating notes.
    #[serde(default)]
    pub notes: Vec<FloatingNote>,
    /// Content.
    pub content: SheetContent,
}

impl Sheet {
    /// Section of the sheet.
    pub fn kind(&self) -> SheetKind {
        match self.content {
            SheetContent::Data(_) => SheetKind::Data,
            SheetContent::Info(_) => SheetKind::Info,
            SheetContent::Results(_) => SheetKind::Results,
            SheetContent::Graph(_) => SheetKind::Graph,
            SheetContent::Layout(_) => SheetKind::Layout,
        }
    }

    /// Data table, if this is a data sheet.
    pub fn as_table(&self) -> Option<&DataTable> {
        match &self.content {
            SheetContent::Data(t) => Some(t),
            _ => None,
        }
    }

    /// Mutable data table.
    pub fn as_table_mut(&mut self) -> Option<&mut DataTable> {
        match &mut self.content {
            SheetContent::Data(t) => Some(t),
            _ => None,
        }
    }

    /// Results, if this is a results sheet.
    pub fn as_results(&self) -> Option<&ResultsSheet> {
        match &self.content {
            SheetContent::Results(r) => Some(r),
            _ => None,
        }
    }

    /// Mutable results.
    pub fn as_results_mut(&mut self) -> Option<&mut ResultsSheet> {
        match &mut self.content {
            SheetContent::Results(r) => Some(r),
            _ => None,
        }
    }

    /// Graph, if this is a graph sheet.
    pub fn as_graph(&self) -> Option<&GraphSpec> {
        match &self.content {
            SheetContent::Graph(g) => Some(g),
            _ => None,
        }
    }

    /// Mutable graph.
    pub fn as_graph_mut(&mut self) -> Option<&mut GraphSpec> {
        match &mut self.content {
            SheetContent::Graph(g) => Some(g),
            _ => None,
        }
    }

    /// Layout, if this is a layout sheet.
    pub fn as_layout(&self) -> Option<&LayoutSpec> {
        match &self.content {
            SheetContent::Layout(l) => Some(l),
            _ => None,
        }
    }

    /// Mutable layout.
    pub fn as_layout_mut(&mut self) -> Option<&mut LayoutSpec> {
        match &mut self.content {
            SheetContent::Layout(l) => Some(l),
            _ => None,
        }
    }

    /// Info sheet.
    pub fn as_info(&self) -> Option<&InfoSheet> {
        match &self.content {
            SheetContent::Info(i) => Some(i),
            _ => None,
        }
    }

    /// Mutable info sheet.
    pub fn as_info_mut(&mut self) -> Option<&mut InfoSheet> {
        match &mut self.content {
            SheetContent::Info(i) => Some(i),
            _ => None,
        }
    }

    /// Replaces every reference to another sheet (analysis input, graph sources, layout
    /// graphs, embedded tables, linked tables of info sheets) through `f`.
    pub fn remap_references(&mut self, f: &dyn Fn(SheetId) -> SheetId) {
        match &mut self.content {
            SheetContent::Results(r) => r.input = f(r.input),
            SheetContent::Graph(g) => g.remap_references(f),
            SheetContent::Layout(l) => {
                for i in &mut l.items {
                    if !i.placeholder {
                        i.graph = f(i.graph);
                    }
                }
                l.annotations.iter_mut().for_each(|a| a.remap_references(f));
            }
            SheetContent::Info(i) => i.linked_table = i.linked_table.map(f),
            SheetContent::Data(_) => {}
        }
    }

    /// Sheets referenced by this sheet (analysis input, graph sources, layout graphs).
    pub fn references(&self) -> Vec<SheetId> {
        match &self.content {
            SheetContent::Results(r) => vec![r.input],
            SheetContent::Graph(g) => g.references(),
            SheetContent::Layout(l) => {
                let mut v: Vec<SheetId> =
                    l.items.iter().filter(|i| i.is_linked()).map(|i| i.graph).collect();
                for a in &l.annotations {
                    a.references(&mut v);
                }
                v.sort();
                v.dedup();
                v
            }
            SheetContent::Info(i) => i.linked_table.into_iter().collect(),
            SheetContent::Data(_) => Vec::new(),
        }
    }
}
