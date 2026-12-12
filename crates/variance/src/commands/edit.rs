//! Undo/redo, clipboard, table row/column edits, and sheet management commands.

#[cfg(target_arch = "wasm32")]
use crate::web::arboard;

use super::Cmd;
use crate::app::App;
use crate::dialogs::{self, Dialog, FindState};
use eframe::egui;
use variance_engine::core::graph::Annotation;
use variance_engine::core::style::Highlight;
use variance_engine::core::table::GridCol;
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::{ExportFormat, ExportSettings, Tag};

/// Encodes RGBA pixels as PNG.
fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    variance_engine::render::picture::encode_png_rgba(w, h, rgba)
}

impl App {
    /// Handles Edit menu and sheet-management commands; returns `Some(cmd)` if unhandled.
    pub(super) fn exec_edit(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        let cmd = self.exec_undo_clipboard_table(ctx, cmd)?;
        self.exec_sheet_management(cmd)
    }

    /// Handles undo/redo, clipboard/selection commands, sorting, and table edit dialogs.
    fn exec_undo_clipboard_table(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::Undo => {
                if self.session.undo() {
                    // Selected objects may be gone or renumbered.
                    self.ui.graph.clear();
                    self.ui.graph.edit = None;
                    self.status("Undone");
                }
            }
            Cmd::Redo => {
                if self.session.redo() {
                    self.ui.graph.clear();
                    self.ui.graph.edit = None;
                    self.status("Redone");
                }
            }
            Cmd::Copy
            | Cmd::Cut
            | Cmd::Paste
            | Cmd::PasteTranspose
            | Cmd::SelectAll
            | Cmd::SelectColumn
            | Cmd::SelectRow
            | Cmd::ExcludeValues
            | Cmd::ClearCells
            | Cmd::CellColor(_)
            | Cmd::InsertRows
            | Cmd::DeleteRows => self.exec_selection_command(ctx, &cmd),
            Cmd::SortByX
            | Cmd::SortByRowTitle
            | Cmd::ReverseRows
            | Cmd::InsertDataSet
            | Cmd::DeleteDataSet => self.exec_table_structure_command(&cmd),
            Cmd::PasteSpecial => self.open_paste_special(),
            Cmd::InsertDialog | Cmd::DeleteDialog => {
                self.open_cells_dialog(cmd == Cmd::InsertDialog);
            }
            Cmd::CopyMethods => self.copy_results_methods(ctx),
            Cmd::Preferences => {
                self.ui.dialog = Dialog::Preferences(Box::new(self.session.prefs.clone()));
            }
            Cmd::Find => self.ui.dialog = Dialog::Find(FindState::default()),
            other => return Some(other),
        }
        None
    }

    /// Dispatches clipboard, selection, exclusion, and row commands to the active sheet view.
    fn exec_selection_command(&mut self, ctx: &egui::Context, cmd: &Cmd) {
        if let Some(id) = self.current_table() {
            crate::views::table::table_command(self, ctx, id, cmd);
        } else if matches!(self.current(), Some((_, SheetKind::Graph | SheetKind::Layout))) {
            self.graph_clipboard(ctx, cmd);
        } else if let Some((id, SheetKind::Info)) = self.current() {
            crate::views::info::list_command(self, ctx, id, cmd);
        } else if let Some((id, SheetKind::Results)) =
            self.current().filter(|_| *cmd == Cmd::ExcludeValues)
        {
            self.exclude_results_value(id);
        } else if matches!(cmd, Cmd::Copy | Cmd::SelectAll) {
            self.copy_results_tab(ctx);
        }
    }

    /// Copies the currently displayed results tab or output table to the clipboard.
    fn copy_results_tab(&mut self, ctx: &egui::Context) {
        // Results: the tab (or output table) shown is copied; Select All copies it
        // too, there being no partial selection of results.
        let Some((id, SheetKind::Results)) = self.current() else { return };
        let Some(book) = self
            .session
            .project
            .sheet(id)
            .and_then(|s| s.as_results())
            .and_then(|r| r.book.as_ref())
        else {
            return;
        };
        let tab = self.ui.results_tab;
        let (text, what) = if tab < book.tabs.len() {
            (
                variance_engine::io::export::result_tab_to_text(book, tab, '\t'),
                book.tabs[tab].name.clone(),
            )
        } else if let Some(out) = book.outputs.get(tab - book.tabs.len()) {
            let t = &out.table;
            (t.copy_tsv(&t.grid_columns(), 0..t.used_rows()), out.name.clone())
        } else {
            (variance_engine::io::export::results_to_text(book, '\t'), "Results".into())
        };
        let comma = self.session.decimal_comma();
        ctx.copy_text(crate::app::decimal_text(&text, comma));
        self.status(crate::i18n::tr_args("\u{201c}{}\u{201d} copied to the clipboard", &[&what]));
    }

    /// Copies a manuscript-ready *Statistical Analysis / Methods* paragraph for the active
    /// results sheet to the clipboard.
    fn copy_results_methods(&mut self, ctx: &egui::Context) {
        let Some((id, SheetKind::Results)) = self.current() else {
            self.status("Select a results sheet first");
            return;
        };
        let Some(rs) = self.session.project.sheet(id).and_then(|s| s.as_results()) else {
            return;
        };
        let text = variance_engine::analysis::methods_paragraph(
            &rs.analysis,
            &rs.params,
            rs.book.as_ref(),
            env!("CARGO_PKG_VERSION"),
        );
        ctx.copy_text(text);
        self.status("Methods paragraph copied to the clipboard");
    }

    /// Executes data-table sort, row-reversal, and data-set insert/delete commands.
    fn exec_table_structure_command(&mut self, cmd: &Cmd) {
        let Some(id) = self.current_table() else { return };
        let col = self.ui.table.cursor.1;
        let ds =
            self.session.project.table(id, None).and_then(
                |t| match crate::views::table::column_at(self, t, col) {
                    Some(GridCol::Y(d, _)) => Some(d),
                    _ => None,
                },
            );
        let n = self.session.project.table(id, None).map_or(0, |t| t.datasets.len());
        let r = match cmd {
            // Graphs and analyses follow the data sets they use.
            Cmd::InsertDataSet => self.session.insert_datasets(id, ds.unwrap_or(n), 1),
            Cmd::DeleteDataSet => {
                if let Some(d) = ds {
                    self.session.delete_datasets(id, d, 1)
                } else {
                    self.status("Put the cursor in the data set to delete");
                    Ok(())
                }
            }
            _ => self.session.edit_table(id, "Edit table", |t| match cmd {
                Cmd::SortByX => t.sort_by_x(),
                Cmd::SortByRowTitle => t.sort_by_row_title(),
                Cmd::ReverseRows => t.reverse_rows(),
                _ => {}
            }),
        };
        self.report(r);
    }

    /// Opens the Paste Special dialog using the current system clipboard text.
    fn open_paste_special(&mut self) {
        let Some((t, SheetKind::Data)) = self.current() else {
            self.status("Paste Special pastes into a data table");
            return;
        };
        let text = arboard::Clipboard::new().and_then(|mut c| c.get_text()).unwrap_or_default();
        let cursor = self
            .session
            .project
            .sheet(t)
            .and_then(|s| s.as_table())
            .map_or(self.ui.table.cursor, |tb| crate::views::table::grid_cursor(self, tb));
        self.ui.dialog =
            Dialog::PasteSpecial(Box::new(dialogs::PasteSpecial::new(t, cursor, text)));
    }

    /// Opens the Insert or Delete cells dialog at the active table cursor.
    fn open_cells_dialog(&mut self, insert: bool) {
        let Some((t, SheetKind::Data)) = self.current() else { return };
        let (row, col) = self.ui.table.cursor;
        let dataset = self
            .session
            .project
            .table(t, None)
            .and_then(|tb| match crate::views::table::column_at(self, tb, col) {
                Some(GridCol::Y(d, _)) => Some(d),
                _ => None,
            })
            .unwrap_or(0);
        self.ui.dialog = Dialog::Cells(dialogs::Cells::new(t, insert, row, dataset));
    }

    /// Handles sheet deletion, renaming, locking, highlighting, duplication, reordering, and links.
    fn exec_sheet_management(&mut self, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::DeleteSheet => self.confirm_delete_sheets(),
            Cmd::DeleteLinkedSheets => {
                if let Some((id, _)) = self.current() {
                    let fam: Vec<SheetId> = self.session.project.family(id).into_iter().collect();
                    self.ui.dialog = Dialog::Confirm(dialogs::ConfirmState {
                        title: "Delete linked sheets".into(),
                        message: crate::i18n::tr_args(
                            "Delete these {} linked sheets (data, analyses, graphs, layouts)?",
                            &[&fam.len()],
                        ),
                        on_yes: vec![Cmd::DeleteSheetsNow(fam)],
                    });
                }
            }
            Cmd::DeleteSheetsNow(ids) => {
                let r = self.session.delete_sheets(&ids);
                self.report(r);
            }
            Cmd::RenameSheet => {
                if let Some((id, _)) = self.current() {
                    let name =
                        self.session.project.sheet(id).map_or_else(String::new, |s| s.name.clone());
                    self.ui.dialog = Dialog::Rename(id, name);
                }
            }
            Cmd::FreezeSheet => {
                if let Some((id, _)) = self.current() {
                    let r = self.session.modify("Lock sheet", &[id], |p| {
                        if let Some(s) = p.sheet_mut(id) {
                            s.frozen = !s.frozen;
                            let frozen = s.frozen;
                            if let Some(r) = s.as_results_mut() {
                                r.frozen = frozen;
                            }
                        }
                        Ok(())
                    });
                    self.report(r);
                }
            }
            Cmd::Highlight(h) => self.highlight_selected_sheets(h),
            Cmd::TagLinkedSheets(h) => {
                let ids = self.linked_sheets();
                let r = self.session.modify("Color tag of the linked sheets", &ids, |p| {
                    for id in &ids {
                        if let Some(s) = p.sheet_mut(*id) {
                            s.highlight = h;
                        }
                    }
                    Ok(())
                });
                if let Err(e) = r {
                    self.status(e.to_string());
                }
            }
            Cmd::DuplicateSheet => {
                if let Some((id, _)) = self.current() {
                    let r = self.session.duplicate_sheet(id);
                    self.report(r);
                }
            }
            Cmd::DuplicateLinkedSheets | Cmd::CopyLinkedSheets => {
                self.duplicate_linked_sheets(cmd == Cmd::CopyLinkedSheets);
            }
            Cmd::ReorderSheets => {
                let kind = self.current().map_or(SheetKind::Data, |(_, k)| k);
                self.ui.dialog = Dialog::Reorder(kind);
            }
            Cmd::Links => self.ui.dialog = Dialog::Links,
            other => return Some(other),
        }
        None
    }

    /// Prompts for confirmation before deleting the active or selected navigator sheets.
    fn confirm_delete_sheets(&mut self) {
        let ids = self.selected_sheets();
        if ids.len() > 1 {
            self.ui.dialog = Dialog::Confirm(dialogs::ConfirmState {
                title: "Delete sheets".into(),
                message: crate::i18n::tr_args(
                    "Delete the {} selected sheets? Analyses using them will become orphaned.",
                    &[&ids.len()],
                ),
                on_yes: vec![Cmd::DeleteSheetsNow(ids)],
            });
            self.ui.nav_selected.clear();
        } else if let Some((id, _)) = self.current() {
            let name = self.session.project.sheet(id).map_or_else(String::new, |s| s.name.clone());
            self.ui.dialog = Dialog::Confirm(dialogs::ConfirmState {
                title: "Delete sheet".into(),
                message: crate::i18n::tr_args(
                    "Delete '{}'? Analyses using it will become orphaned.",
                    &[&name],
                ),
                on_yes: vec![Cmd::DeleteSheetsNow(vec![id])],
            });
        }
    }

    /// Applies a highlight color to every sheet selected in the navigator as one undo step.
    fn highlight_selected_sheets(&mut self, h: Highlight) {
        let ids = self.selected_sheets();
        if !ids.is_empty() {
            let r = self.session.modify("Highlight sheet", &ids, |p| {
                for id in &ids {
                    if let Some(s) = p.sheet_mut(*id) {
                        s.highlight = h;
                    }
                }
                Ok(())
            });
            self.report(r);
        }
    }

    /// Duplicates the active sheet's linked family, optionally clearing copied data tables.
    fn duplicate_linked_sheets(&mut self, clear: bool) {
        if let Some((id, _)) = self.current() {
            let r =
                self.session.duplicate_family(id, if clear { "New " } else { "Copy of " }, clear);
            if let Some(ids) = self.report(r) {
                if let Some(first) = ids.first() {
                    self.session.current = Some(*first);
                }
                self.status(if clear {
                    "Linked sheets copied with an empty table: enter new data to analyze and plot them like the original"
                } else {
                    "Linked sheets duplicated"
                });
            }
        }
    }

    /// Copy, cut, paste and select all on graphs and layouts.
    pub fn graph_clipboard(&mut self, ctx: &egui::Context, cmd: &Cmd) {
        let Some((id, kind)) = self.current() else { return };
        match cmd {
            Cmd::SelectAll => crate::objects::select_all(self),
            Cmd::Copy | Cmd::Cut => self.graph_copy_or_cut(id, kind, *cmd == Cmd::Cut),
            Cmd::ClearCells => {
                // Edit › Clear (Del) deletes the selection of the graph or layout.
                let tags = crate::objects::selection(self);
                if tags.iter().any(|t| matches!(t, Tag::Annotation(_) | Tag::LayoutItem(_))) {
                    crate::objects::apply(self, crate::objects::ObjectOp::Delete);
                } else if kind == SheetKind::Graph {
                    crate::views::graph::delete_elements(self, id, &tags);
                }
            }
            Cmd::Paste => {
                self.graph_paste(id, kind);
                let _ = ctx;
            }
            _ => {}
        }
    }

    /// Copies or cuts selected annotations, a layout item graph, or the whole sheet as an image.
    fn graph_copy_or_cut(&mut self, id: SheetId, kind: SheetKind, cut: bool) {
        let n = crate::objects::copy_objects(self);
        // A graph selected on a layout is copied as a picture (Cut also removes it
        // from the layout; the graph sheet stays).
        let item_graph = (kind == SheetKind::Layout)
            .then(|| match self.ui.graph.selected {
                Some(Tag::LayoutItem(i)) => self
                    .session
                    .project
                    .sheet(id)
                    .and_then(|s| s.as_layout())
                    .and_then(|l| l.items.get(i))
                    .filter(|it| it.is_linked())
                    .map(|it| it.graph),
                _ => None,
            })
            .flatten();
        if n > 0 {
            if cut {
                crate::objects::apply(self, crate::objects::ObjectOp::Delete);
            }
            self.status(crate::i18n::tr_args("{} object(s) copied", &[&n]));
        } else if let Some(g) = item_graph {
            self.copy_sheet_picture(g);
            if cut {
                crate::objects::apply(self, crate::objects::ObjectOp::Delete);
            }
        } else if !cut {
            self.copy_sheet_picture(id);
        }
    }

    /// Pastes copied annotations or a system-clipboard image/text onto a graph or layout.
    fn graph_paste(&mut self, id: SheetId, kind: SheetKind) {
        if crate::objects::paste_objects(self, id) {
            return;
        }
        // A picture or a text of the system clipboard.
        match arboard::Clipboard::new() {
            Ok(mut cb) => {
                if let Ok(img) = cb.get_image()
                    && let Some(png) = encode_png(img.width as u32, img.height as u32, &img.bytes)
                {
                    let (w, h) = (img.width as f32 * 0.75, img.height as f32 * 0.75);
                    let s = (300.0 / w.max(1.0)).min(1.0);
                    let a = Annotation::Image {
                        x: 20.0,
                        y: 20.0,
                        w: w * s,
                        h: h * s,
                        data: png,
                        border: false,
                        crop: [0.0; 4],
                        quarter_turns: 0,
                    };
                    self.push_annotation(id, kind, a, "Paste picture");
                    return;
                }
                if let Ok(text) = cb.get_text()
                    && !text.trim().is_empty()
                {
                    self.push_annotation(
                        id,
                        kind,
                        Annotation::text(20.0, 20.0, text.trim(), 11.0),
                        "Paste text",
                    );
                }
            }
            Err(e) => self.status(crate::i18n::tr_args("Clipboard unavailable: {}", &[&e])),
        }
    }

    /// Exclude Values on results: the value under the cursor of the output table shown.
    pub fn exclude_results_value(&mut self, id: SheetId) {
        let Some(book) = self
            .session
            .project
            .sheet(id)
            .and_then(|s| s.as_results())
            .and_then(|r| r.book.as_ref())
        else {
            return;
        };
        let Some(output) = self.ui.results_tab.checked_sub(book.tabs.len()) else {
            self.status("Values can be excluded in the output tables of results (tabs marked ⊞)");
            return;
        };
        let (row, col) = self.ui.results_cursor;
        let dataset =
            book.outputs.get(output).and_then(|o| match o.table.grid_columns().get(col) {
                Some(GridCol::Y(d, _)) => Some(*d),
                _ => None,
            });
        let Some(d) = dataset else {
            self.status("Select a Y value of the output table first");
            return;
        };
        let r = self.session.toggle_results_exclusion(id, output, &[(d, row)]);
        self.done(r, |excluded| {
            if excluded { "Value excluded".into() } else { "Value included again".into() }
        });
    }

    /// Copies the current sheet: a graph or a layout as a picture, a data table or results
    /// as text that spreadsheets and documents paste as a table, the notes of an info sheet.
    pub fn copy_sheet(&mut self) {
        let Some((id, kind)) = self.current() else { return };
        let text = match kind {
            SheetKind::Graph | SheetKind::Layout => {
                self.copy_sheet_picture(id);
                return;
            }
            SheetKind::Data => self.session.project.table(id, None).map(|t| {
                variance_engine::io::export::table_to_text(
                    t,
                    variance_engine::io::export::TableExport::tsv(),
                )
            }),
            SheetKind::Results => {
                let rs = self.session.project.sheet(id).and_then(|s| s.as_results());
                rs.and_then(|r| r.book.as_ref()).map(|b| {
                    let tab = self.ui.results_tab;
                    if tab < b.tabs.len() {
                        variance_engine::io::export::result_tab_to_text(b, tab, '\t')
                    } else {
                        b.outputs.get(tab - b.tabs.len()).map_or_else(String::new, |o| {
                            variance_engine::io::export::table_to_text(
                                &o.table,
                                variance_engine::io::export::TableExport::tsv(),
                            )
                        })
                    }
                })
            }
            SheetKind::Info => self.session.project.sheet(id).and_then(|s| s.as_info()).map(|i| {
                let mut out: Vec<String> =
                    i.constants.iter().map(|c| format!("{}\t{}", c.name, c.value)).collect();
                if !i.notes.trim().is_empty() {
                    out.push(String::new());
                    out.push(i.notes.clone());
                }
                out.join("\n")
            }),
        };
        let Some(text) = text.filter(|t| !t.trim().is_empty()) else {
            self.status("Nothing to copy on this sheet");
            return;
        };
        let text = crate::app::decimal_text(&text, self.session.decimal_comma());
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(text)) {
            Ok(()) => self
                .status("Sheet copied to the clipboard: paste it in a spreadsheet or a document"),
            Err(e) => self.status(crate::i18n::tr_args("Could not copy: {}", &[&e])),
        }
    }

    /// Renders a graph or layout as vector EMF + 300 dpi PNG and copies it to the system clipboard.
    fn copy_sheet_picture(&mut self, id: SheetId) {
        let Some(dl) = self.session.render(id) else { return };
        // 300 dpi PNG + lossless vector EMF: Office applications paste crisp vector EMF while
        // browsers and raster editors paste the 300 dpi PNG/bitmap.
        let settings = ExportSettings { dpi: 300.0, ..Default::default() };
        let emf = variance_engine::render::emf::to_emf(&dl);
        if let Ok(png) = variance_engine::render::export(&dl, ExportFormat::Png, settings)
            && matches!(variance_engine::system::copy_vector_image(&emf, &png), Ok(true))
        {
            self.status(
                "Graph copied to the clipboard (vector EMF + 300 dpi PNG): paste it in any document",
            );
            return;
        }
        let img = match variance_engine::render::raster::to_rgba(&dl, ExportFormat::Png, settings) {
            Ok(img) => img,
            Err(e) => {
                self.status(e.to_string());
                return;
            }
        };
        let (w, h) = img.dimensions();
        let data = arboard::ImageData {
            width: w as usize,
            height: h as usize,
            bytes: std::borrow::Cow::Owned(img.into_raw()),
        };
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_image(data)) {
            Ok(()) => {
                self.status("Graph copied to the clipboard as a picture: paste it in any document");
            }
            Err(e) => self.status(crate::i18n::tr_args("Could not copy the picture: {}", &[&e])),
        }
    }
}
