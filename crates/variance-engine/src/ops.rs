//! Project-level operations: merging projects, saving copies, families and templates,
//! printing, Office documents, files linked to data tables, attachments and pictures.

use crate::session::{EngineError, EngineResult, Session};
use std::path::{Path, PathBuf};
use variance_core::graph::Annotation;
use variance_core::project::Attachment;
use variance_core::table::{Cell, DataLink, DataTable};
use variance_core::{
    CoreError, MAX_DATA_TABLES, MAX_LAYOUTS, Project, SheetContent, SheetId, SheetKind,
};
use variance_io::import::ImportOptions;
use variance_io::office::{DocxOptions, OfficeItem, PptxOptions};
use variance_render::graph::embedded_cells;

/// Image format used to embed graphs and layouts inside Word or PowerPoint documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OfficeImageFormat {
    /// High-resolution lossless PNG (compatible with Word, PowerPoint, LibreOffice, Google Docs).
    #[default]
    Png,
    /// Vector Enhanced Metafile (lossless scaling inside Microsoft Office).
    Emf,
}

/// Complete options controlling Word (`.docx`) and PowerPoint (`.pptx`) exports.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OfficeOptions {
    /// Raster resolution in DPI when embedding PNG figures.
    pub dpi: f32,
    /// Render PNG figures with a transparent background instead of opaque white.
    pub transparent: bool,
    /// Figure embedding format (PNG raster or EMF vector).
    pub image_format: OfficeImageFormat,
    /// Word document page layout options.
    pub docx: DocxOptions,
    /// PowerPoint slide layout options.
    pub pptx: PptxOptions,
}

impl Default for OfficeOptions {
    fn default() -> Self {
        Self {
            dpi: 300.0,
            transparent: false,
            image_format: OfficeImageFormat::Png,
            docx: DocxOptions::default(),
            pptx: PptxOptions::default(),
        }
    }
}

/// Builds an [`EngineError::Other`] from a message.
fn other(msg: impl Into<String>) -> EngineError {
    EngineError::Other(msg.into())
}

/// Modification time of a file (seconds since the epoch), 0 when unknown.
fn modified(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

/// File name made safe for every file system.
pub fn safe_file_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c }
        })
        .collect();
    let s = s.trim().trim_end_matches('.').to_string();
    if s.is_empty() { "untitled".into() } else { s }
}

/// Which Office application a document is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficeKind {
    /// Microsoft Word (.docx).
    Word,
    /// Microsoft PowerPoint (.pptx).
    PowerPoint,
}

/// Whether two paths designate the same file (resolving links, and letter case where the
/// file system ignores it).
fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => {
            a == b
                || (cfg!(windows)
                    && a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase())
        }
        _ => a == b,
    }
}

impl Session {
    // ------------------------------------------------------------ files
    /// Saves a copy of the project without changing its file name or its saved state.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if writing the file fails.
    pub fn save_copy(&self, path: &Path) -> EngineResult<()> {
        variance_io::project::save(&self.project, path)?;
        Ok(())
    }

    /// Renames the project file: saves it under `path` and deletes the previous file,
    /// unless both names designate the same file (same name with another case on Windows,
    /// a name given without its extension, a link).
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if saving the new file or deleting the old one fails.
    pub fn rename_file(&mut self, path: &Path) -> EngineResult<()> {
        let old = self.path.clone();
        self.save(Some(path))?;
        // `save` may have added the extension: compare with the file actually written.
        if let (Some(old), Some(new)) = (old, self.path.clone())
            && old.exists()
            && !same_file(&old, &new)
        {
            std::fs::remove_file(old)?;
        }
        Ok(())
    }

    /// A project holding the family of `id` (data, analyses, graphs, layouts, linked info
    /// sheets); `template` empties the data tables.
    pub fn family_project(&self, id: SheetId, template: bool) -> Project {
        let fam = self.project.family(id);
        let mut p = Project::new();
        p.sheets = self.project.sheets.iter().filter(|s| fam.contains(&s.id)).cloned().collect();
        p.next_id = self.project.next_id;
        p.equations = self.project.equations.clone();
        p.color_schemes = self.project.color_schemes.clone();
        p.attachments =
            self.project.attachments.iter().filter(|a| fam.contains(&a.sheet)).cloned().collect();
        if template {
            variance_io::project::make_template(&mut p);
        }
        p
    }

    /// Saves the family of `id` as a separate project (or template).
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if writing the file fails.
    pub fn save_family(&self, id: SheetId, path: &Path, template: bool) -> EngineResult<()> {
        variance_io::project::save(&self.family_project(id, template), path)?;
        Ok(())
    }

    /// Adds every sheet of another project file to this project (identifiers and names
    /// are made unique, references between the merged sheets are kept). Returns the new
    /// sheets.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if opening `path` fails.
    pub fn merge(&mut self, path: &Path) -> EngineResult<Vec<SheetId>> {
        self.merge_with_report(path).map(|(created, _)| created)
    }

    /// Adds sheets from a project file and returns the new sheets and any import notice.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if opening `path` fails, or [`EngineError::Core`] if project
    /// sheet limits would be exceeded.
    pub fn merge_with_report(
        &mut self,
        path: &Path,
    ) -> EngineResult<(Vec<SheetId>, Option<String>)> {
        let opened = variance_io::project::open_with_report(path)?;
        let all: Vec<SheetId> = opened.project.sheets.iter().map(|s| s.id).collect();
        let created = self.merge_project_sheets(&opened.project, &all, true, "Merge project")?;
        Ok((created, opened.import_notice))
    }

    /// Adds only the chosen `selected` sheets from `other_project` in a single undoable step.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Core`] if adding the selected sheets would exceed project limits.
    pub fn merge_selected(
        &mut self,
        other_project: &Project,
        selected: &[SheetId],
    ) -> EngineResult<Vec<SheetId>> {
        let created = self.merge_project_sheets(other_project, selected, false, "Import sheets")?;
        if let Some(first) = created
            .iter()
            .copied()
            .find(|&id| self.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Data))
            .or_else(|| created.first().copied())
        {
            self.current = Some(first);
        }
        Ok(created)
    }

    /// Shared implementation for full and selective project merges.
    fn merge_project_sheets(
        &mut self,
        other_project: &Project,
        selected: &[SheetId],
        include_scripts: bool,
        label: &str,
    ) -> EngineResult<Vec<SheetId>> {
        let sheets: Vec<_> =
            other_project.sheets.iter().filter(|s| selected.contains(&s.id)).collect();
        if sheets.is_empty() {
            return Ok(Vec::new());
        }
        let add_data = sheets.iter().filter(|s| s.kind() == SheetKind::Data).count();
        if self.sheets(SheetKind::Data).len() + add_data > MAX_DATA_TABLES {
            return Err(EngineError::Core(CoreError::Limit(format!(
                "At most {MAX_DATA_TABLES} data tables per project"
            ))));
        }
        let add_layouts = sheets.iter().filter(|s| s.kind() == SheetKind::Layout).count();
        if self.sheets(SheetKind::Layout).len() + add_layouts > MAX_LAYOUTS {
            return Err(EngineError::Core(CoreError::Limit(format!(
                "At most {MAX_LAYOUTS} layouts per project"
            ))));
        }
        let created = self.modify(label, &[], |p| {
            let map: Vec<(SheetId, SheetId)> =
                sheets.iter().map(|s| (s.id, p.allocate_id())).collect();
            let remap = |old: SheetId| map.iter().find(|(o, _)| *o == old).map_or(old, |(_, n)| *n);
            for s in &sheets {
                let mut sheet = (*s).clone();
                sheet.id = remap(s.id);
                if let SheetContent::Info(info) = &mut sheet.content
                    && info.linked_table.is_some_and(|t| !map.iter().any(|(o, _)| *o == t))
                {
                    info.linked_table = None;
                }
                sheet.remap_references(&remap);
                sheet.name = p.unique_name(sheet.kind(), &sheet.name);
                p.insert_sheet(sheet, None);
            }
            for e in &other_project.equations {
                if !p.equations.iter().any(|x| x.name == e.name) {
                    p.equations.push(e.clone());
                }
            }
            for c in &other_project.color_schemes {
                if !p.color_schemes.iter().any(|x| x.name == c.name) {
                    p.color_schemes.push(c.clone());
                }
            }
            if include_scripts {
                p.scripts.extend(other_project.scripts.iter().cloned());
            }
            p.attachments.extend(
                other_project
                    .attachments
                    .iter()
                    .filter(|a| map.iter().any(|(o, _)| *o == a.sheet))
                    .map(|a| Attachment { sheet: remap(a.sheet), ..a.clone() }),
            );
            Ok(map.into_iter().map(|(_, n)| n).collect::<Vec<_>>())
        })?;
        for &id in &created {
            if self.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Results) {
                self.recalc(id);
            }
        }
        Ok(created)
    }

    /// What the XML exchange format cannot hold: the elements that would be
    /// lost when exporting this project for another program.
    pub fn compatibility_report(&self) -> Vec<String> {
        let count = |k: SheetKind| self.sheets(k).len();
        let mut lost = Vec::new();
        let (results, graphs, layouts) =
            (count(SheetKind::Results), count(SheetKind::Graph), count(SheetKind::Layout));
        if results > 0 {
            lost.push(format!(
                "{results} analysis sheet(s): parameters and results are specific to Variance"
            ));
        }
        if graphs + layouts > 0 {
            lost.push(format!("{graphs} graph(s) and {layouts} layout(s)"));
        }
        let notes: usize = self.project.sheets.iter().map(|s| s.notes.len()).sum();
        if notes > 0 {
            lost.push(format!("{notes} sticky note(s)"));
        }
        if !self.project.attachments.is_empty() {
            lost.push(format!("{} attached file(s)", self.project.attachments.len()));
        }
        if !self.project.equations.is_empty() {
            lost.push(format!("{} custom equation(s)", self.project.equations.len()));
        }
        let linked = self
            .project
            .sheets
            .iter()
            .filter(|s| s.as_table().is_some_and(|t| t.link.is_some()))
            .count();
        if linked > 0 {
            lost.push(format!("{linked} link(s) between data tables and files"));
        }
        lost
    }

    // ------------------------------------------------------------ printing, Office
    /// Multi-page PDF of the given sheets (graphs fitted to A4, tables paginated).
    pub fn document_pdf(&self, ids: &[SheetId]) -> Vec<u8> {
        let pages = variance_render::print::document_pages(&self.project, ids, self.render_options);
        variance_render::pdf::to_pdf_pages(&pages.iter().collect::<Vec<_>>())
    }

    /// Writes the PDF of the given sheets in the temporary folder and sends it to the
    /// default printer. Returns the PDF path.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if writing the temporary PDF or invoking the printer fails.
    pub fn print(&self, ids: &[SheetId]) -> EngineResult<PathBuf> {
        let path = self.temp_document(ids, "pdf")?;
        variance_io::fs::write(&path, self.document_pdf(ids))?;
        crate::system::print_file(&path)?;
        Ok(path)
    }

    /// File in the temporary folder named after the first sheet.
    fn temp_document(&self, ids: &[SheetId], ext: &str) -> EngineResult<PathBuf> {
        let dir = crate::system::temp_folder("Variance")?;
        std::fs::create_dir_all(&dir)?;
        let name = ids
            .first()
            .and_then(|id| self.project.sheet(*id))
            .map_or_else(|| "Variance".to_string(), |s| safe_file_name(&s.name));
        Ok(dir.join(format!("{name}.{ext}")))
    }

    /// Items of an Office document with default 300 dpi PNG figures.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Other`] if a graph produces nothing to draw, or
    /// [`EngineError::Export`] if PNG rasterization fails.
    pub fn office_items(&self, ids: &[SheetId]) -> EngineResult<Vec<OfficeItem>> {
        self.office_items_with(ids, &OfficeOptions::default())
    }

    /// Items of an Office document using explicit figure resolution, format, and transparency.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Other`] if a graph produces nothing to draw, or
    /// [`EngineError::Export`] if figure export fails.
    pub fn office_items_with(
        &self,
        ids: &[SheetId],
        opts: &OfficeOptions,
    ) -> EngineResult<Vec<OfficeItem>> {
        let mut items = Vec::new();
        for &id in ids {
            let Some(sheet) = self.project.sheet(id) else { continue };
            let title = sheet.name.clone();
            match &sheet.content {
                SheetContent::Graph(_) | SheetContent::Layout(_) => {
                    let dl = self.render(id).ok_or_else(|| other("nothing to draw"))?;
                    match opts.image_format {
                        OfficeImageFormat::Png => {
                            let png = variance_render::export(
                                &dl,
                                variance_render::ExportFormat::Png,
                                variance_render::ExportSettings {
                                    dpi: opts.dpi,
                                    transparent: opts.transparent,
                                    ..Default::default()
                                },
                            )?;
                            items.push(OfficeItem::Picture {
                                title,
                                png,
                                width_pt: dl.width,
                                height_pt: dl.height,
                            });
                        }
                        OfficeImageFormat::Emf => {
                            let emf = variance_render::export(
                                &dl,
                                variance_render::ExportFormat::Emf,
                                variance_render::ExportSettings::default(),
                            )?;
                            items.push(OfficeItem::EmfPicture {
                                title,
                                emf,
                                width_pt: dl.width,
                                height_pt: dl.height,
                            });
                        }
                    }
                }
                SheetContent::Data(_) => items.push(OfficeItem::Table {
                    title,
                    rows: embedded_cells(
                        &self.project,
                        id,
                        None,
                        variance_core::graph::TableSource::Data,
                        usize::MAX,
                    ),
                }),
                SheetContent::Results(r) => {
                    for (i, tab) in r.book.iter().flat_map(|b| b.tabs.iter()).enumerate() {
                        items.push(OfficeItem::Table {
                            title: format!("{title} - {}", tab.name),
                            rows: embedded_cells(
                                &self.project,
                                id,
                                None,
                                variance_core::graph::TableSource::ResultsTab(i),
                                usize::MAX,
                            ),
                        });
                    }
                }
                SheetContent::Info(info) => {
                    let mut rows = vec![vec!["Constant".to_string(), "Value".to_string()]];
                    rows.extend(
                        info.constants.iter().map(|c| vec![c.name.clone(), c.value.clone()]),
                    );
                    items.push(OfficeItem::Table { title: title.clone(), rows });
                    if !info.notes.trim().is_empty() {
                        items.push(OfficeItem::Notes {
                            title: format!("{title} - Notes"),
                            text: info.notes.clone(),
                            format: info.format.clone(),
                        });
                    }
                }
            }
        }
        Ok(items)
    }

    /// Creates a Word or PowerPoint document from the given sheets in the temporary
    /// folder and opens it. Returns the document path.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] if rendering items, building the document, writing it or
    /// launching the system application fails.
    pub fn send_to_office(&self, ids: &[SheetId], kind: OfficeKind) -> EngineResult<PathBuf> {
        self.export_office(ids, kind, &OfficeOptions::default(), None)
    }

    /// Builds a Word or PowerPoint document with explicit [`OfficeOptions`]. When `dest` is
    /// `Some(path)`, writes directly to `path`; when `None`, writes into the temporary folder
    /// and opens the document with its default application.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] if rendering items, building the archive, writing the file, or
    /// launching the system opener fails.
    pub fn export_office(
        &self,
        ids: &[SheetId],
        kind: OfficeKind,
        opts: &OfficeOptions,
        dest: Option<&Path>,
    ) -> EngineResult<PathBuf> {
        let items = self.office_items_with(ids, opts)?;
        let (bytes, ext) = match kind {
            OfficeKind::Word => (variance_io::office::docx_with(&items, &opts.docx)?, "docx"),
            OfficeKind::PowerPoint => (variance_io::office::pptx_with(&items, &opts.pptx)?, "pptx"),
        };
        let path = match dest {
            Some(p) => p.to_path_buf(),
            None => self.temp_document(ids, ext)?,
        };
        variance_io::fs::write(&path, bytes)?;
        if dest.is_none() {
            crate::system::open_path(&path)?;
        }
        Ok(path)
    }

    /// Prepares an e-mail: the sheet (PDF), its family or the whole project (project
    /// file) is written in the temporary folder and shown next to a new message.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if writing the temporary file or launching the mail client
    /// fails.
    pub fn send_mail(&self, ids: &[SheetId], as_project: bool) -> EngineResult<PathBuf> {
        let path = if as_project {
            let path = self.temp_document(ids, "var")?;
            let family_root = ids.first().copied();
            match (family_root, ids.len() < self.project.sheets.len()) {
                (Some(id), true) => self.save_family(id, &path, false)?,
                _ => self.save_copy(&path)?,
            }
            path
        } else {
            let path = self.temp_document(ids, "pdf")?;
            variance_io::fs::write(&path, self.document_pdf(ids))?;
            path
        };
        let subject =
            path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().to_string());
        crate::system::mail_with_attachment(&subject, &path)?;
        Ok(path)
    }

    // ------------------------------------------------------------ analyses
    /// Computes the renamed sheet title when a results sheet follows its input table name.
    fn renamed_for_input(
        &self,
        id: SheetId,
        old_input: SheetId,
        new_input: SheetId,
        def: Option<&variance_analysis::AnalysisDef>,
    ) -> Option<String> {
        let def = def.filter(|_| new_input != old_input)?;
        let name_of = |s: SheetId| self.project.sheet(s).map(|s| s.name.clone());
        let short = crate::session::short_name(def.name);
        let old = format!("{} – {short}", name_of(old_input)?);
        let current = name_of(id)?;
        let numbered = current
            .strip_prefix(&old)
            .is_some_and(|rest| rest.trim().chars().all(|c| c.is_ascii_digit()));
        numbered.then(|| format!("{} – {short}", name_of(new_input).unwrap_or_default()))
    }

    /// Graphs still plotting curves or annotations from `id` on a different source than
    /// `(input, input_output)`.
    fn stale_result_graphs(
        &self,
        id: SheetId,
        input: SheetId,
        input_output: Option<usize>,
    ) -> Vec<SheetId> {
        self.project
            .sheets
            .iter()
            .filter(|s| {
                s.as_graph().is_some_and(|g| {
                    (g.source != input || g.source_output != input_output)
                        && (g.curves.iter().any(|c| c.results == id)
                            || g.pairwise.as_ref().is_some_and(|x| x.results == id)
                            || g.letters.as_ref().is_some_and(|x| x.results == id))
                })
            })
            .map(|s| s.id)
            .collect()
    }

    /// Changes the data analysed by a results sheet ("Analyzed Data…"): input sheet, output
    /// table of a results input, data sets (empty = all). Recomputes the analysis.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Other`] if `id` is locked or not a results sheet, if `input`
    /// creates a cycle or has no compatible data table, or [`EngineError::Core`] if `id` does
    /// not exist.
    pub fn set_input(
        &mut self,
        id: SheetId,
        input: SheetId,
        input_output: Option<usize>,
        datasets: Vec<usize>,
    ) -> EngineResult<()> {
        let rs = self
            .project
            .sheet(id)
            .and_then(variance_core::Sheet::as_results)
            .cloned()
            .ok_or_else(|| other("not a results sheet"))?;
        if rs.frozen || self.project.get(id)?.frozen {
            return Err(other("these results are locked: unlock them to change the data analyzed"));
        }
        if input == id || self.project.downstream(id).contains(&input) {
            return Err(other("an analysis cannot analyse its own results"));
        }
        let table = self
            .project
            .table(input, input_output)
            .ok_or_else(|| other("there is no data table to analyze there"))?;
        let def = variance_analysis::find(&rs.analysis);
        if let Some(def) = def.filter(|d| !d.accepts(table.kind)) {
            return Err(other(format!(
                "{} cannot analyze a {} table",
                crate::session::short_name(def.name),
                table.kind.label()
            )));
        }
        let rename = self.renamed_for_input(id, rs.input, input, def);
        // Curves and comparisons of these results drawn over other data leave those graphs;
        // the curves go on the graphs of the new data.
        let stale = self.stale_result_graphs(id, input, input_output);
        let had_curves = self
            .project
            .sheets
            .iter()
            .any(|s| s.as_graph().is_some_and(|g| g.curves.iter().any(|c| c.results == id)));
        let mut touched = vec![id];
        touched.extend(&stale);
        let mark = self.undo_mark();
        self.modify_analysis("Analyzed data", id, &touched, |p| {
            if let Some(name) = &rename {
                let unique = p.unique_name(SheetKind::Results, name);
                if let Some(s) = p.sheet_mut(id) {
                    s.name = unique;
                }
            }
            let r = p
                .sheet_mut(id)
                .and_then(variance_core::Sheet::as_results_mut)
                .ok_or_else(|| other("not a results sheet"))?;
            r.input = input;
            r.input_output = input_output;
            r.datasets = datasets;
            r.orphaned = false;
            for g in &stale {
                if let Some(spec) = p.sheet_mut(*g).and_then(variance_core::Sheet::as_graph_mut) {
                    spec.curves.retain(|c| c.results != id);
                    if spec.pairwise.as_ref().is_some_and(|x| x.results == id) {
                        spec.pairwise = None;
                    }
                    if spec.letters.as_ref().is_some_and(|x| x.results == id) {
                        spec.letters = None;
                    }
                }
            }
            Ok(())
        })?;
        if had_curves {
            self.show_curves(id, false);
        }
        self.squash_undo(mark, "Analyzed data");
        Ok(())
    }

    // ------------------------------------------------------------ linked files
    /// Imports a file into a data table and keeps a link to it: the table is imported
    /// again whenever the file changes ([`Session::refresh_links`]).
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] if reading the file, serializing options or editing the table
    /// fails.
    pub fn import_linked(
        &mut self,
        id: SheetId,
        path: &Path,
        row: usize,
        col: usize,
        opts: &ImportOptions,
    ) -> EngineResult<()> {
        self.import_into(id, path, row, col, opts)?;
        let grid = variance_io::import::read_grid(path, opts)?;
        let (grid, _) = variance_io::import::filter_grid(grid, opts);
        let link = DataLink {
            path: path.display().to_string(),
            options: serde_json::to_value(opts).map_err(|e| other(e.to_string()))?,
            at: (row, col),
            modified: modified(path),
            whole_table: false,
            size: grid_size(&grid),
        };
        self.edit_table(id, "Link to file", |t| t.link = Some(link))
    }

    /// Links a table created from a file (see [`Session::import_new`]) to that file: when
    /// the file changes, the table is rebuilt from it with the same options.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] if serializing options or editing the table fails.
    pub fn link_whole_table(
        &mut self,
        id: SheetId,
        path: &Path,
        opts: &ImportOptions,
    ) -> EngineResult<()> {
        let link = DataLink {
            path: path.display().to_string(),
            options: serde_json::to_value(opts).map_err(|e| other(e.to_string()))?,
            at: (0, 0),
            modified: modified(path),
            whole_table: true,
            size: (0, 0),
        };
        self.edit_table(id, "Link to file", |t| t.link = Some(link))
    }

    /// Imports again the data tables whose linked file changed. Returns one message per
    /// table updated or failing.
    pub fn refresh_links(&mut self) -> Vec<String> {
        let linked: Vec<(SheetId, DataLink)> = self
            .project
            .sheets
            .iter()
            .filter_map(|s| Some((s.id, s.as_table()?.link.clone()?)))
            .collect();
        let mut messages = Vec::new();
        for (id, link) in linked {
            let path = PathBuf::from(&link.path);
            let m = modified(&path);
            if m == 0 || m <= link.modified {
                continue;
            }
            let name = self.project.sheet(id).map_or_else(String::new, |s| s.name.clone());
            match self.reimport(id, &link, &path, m) {
                Ok(()) => messages.push(format!("'{name}' updated from {}", path.display())),
                Err(e) => messages.push(format!("'{name}': {e}")),
            }
        }
        messages
    }

    /// Imports the linked file of a table now (Edit › Links… › Update).
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Other`] if `id` is not linked to a file, or propagates errors
    /// from reading and re-importing the file.
    pub fn update_link(&mut self, id: SheetId) -> EngineResult<()> {
        let link = self
            .project
            .sheet(id)
            .and_then(|s| s.as_table()?.link.clone())
            .ok_or_else(|| other("this table is not linked to a file"))?;
        let path = PathBuf::from(&link.path);
        self.reimport(id, &link, &path, modified(&path))
    }

    /// Re-imports a linked file into table `id` and records the updated timestamp `m`.
    fn reimport(&mut self, id: SheetId, link: &DataLink, path: &Path, m: u64) -> EngineResult<()> {
        let opts: ImportOptions = serde_json::from_value(link.options.clone()).unwrap_or_default();
        if link.whole_table {
            let kind = self
                .project
                .table(id, None)
                .map(|t| t.kind)
                .ok_or_else(|| other("not a data table"))?;
            let (mut fresh, _) = variance_io::import::import_file(path, kind, &opts)?;
            let mut link = link.clone();
            link.modified = m;
            fresh.link = Some(link);
            return self.edit_table(id, "Update linked data", |t| *t = fresh);
        }
        let grid = variance_io::import::read_grid(path, &opts)?;
        let (grid, _) = variance_io::import::filter_grid(grid, &opts);
        let (row, col) = link.at;
        let size = grid_size(&grid);
        self.edit_table(id, "Update linked data", |t| {
            // Only the block of the previous import is cleared: the rest of the table stays.
            clear_block(t, row, col, link.size);
            variance_io::import::insert_into(t, &grid, row, col);
            if let Some(l) = t.link.as_mut() {
                l.modified = m;
                l.size = size;
            }
        })
    }

    /// Removes the link between a table and its file (the data stay).
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Session::edit_table`].
    pub fn break_link(&mut self, id: SheetId) -> EngineResult<()> {
        self.edit_table(id, "Break link", |t| t.link = None)
    }

    // ------------------------------------------------------------ attachments, pictures
    /// Stores a file in the project, attached to a sheet (e.g. an audio note).
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if reading `path` fails.
    pub fn attach_file(&mut self, sheet: SheetId, path: &Path) -> EngineResult<()> {
        let data = variance_io::fs::read(path)?;
        let name = path
            .file_name()
            .map_or_else(|| "file".to_string(), |n| n.to_string_lossy().to_string());
        self.attach_bytes(sheet, name, data)
    }

    /// Stores data in the project as a file attached to a sheet (a recorded audio note).
    ///
    /// # Errors
    ///
    /// Propagates any error from the underlying project modification.
    pub fn attach_bytes(
        &mut self,
        sheet: SheetId,
        name: String,
        data: Vec<u8>,
    ) -> EngineResult<()> {
        self.modify("Attach file", &[], |p| {
            p.attachments.push(Attachment { sheet, name, data: data.into() });
            Ok(())
        })
    }

    /// Writes an attached file to the temporary folder and opens it with its default
    /// application.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Other`] if `index` is out of range, or [`EngineError::Io`] if
    /// writing or opening the temporary file fails.
    pub fn open_attachment(&self, index: usize) -> EngineResult<PathBuf> {
        let a = self.project.attachments.get(index).ok_or_else(|| other("no such attachment"))?;
        // The browser opens nothing itself: the file is handed over as a download.
        if cfg!(target_arch = "wasm32") {
            let path = PathBuf::from(safe_file_name(&a.name));
            variance_io::fs::write(&path, &a.data)?;
            return Ok(path);
        }
        let dir = crate::system::temp_folder("Variance")?;
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(safe_file_name(&a.name));
        variance_io::fs::write(&path, &a.data)?;
        crate::system::open_path(&path)?;
        Ok(path)
    }

    /// Removes an attached file.
    ///
    /// # Errors
    ///
    /// Propagates any error from the underlying project modification.
    pub fn remove_attachment(&mut self, index: usize) -> EngineResult<()> {
        self.modify("Remove attachment", &[], |p| {
            if index < p.attachments.len() {
                p.attachments.remove(index);
            }
            Ok(())
        })
    }

    /// Places a PNG or JPEG picture on a graph or layout at its natural size (96 dpi),
    /// reduced to at most 300 points wide.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Io`] if reading `path` fails, or [`EngineError::Other`] if the
    /// image format is unsupported or `sheet` is neither a graph nor a layout.
    pub fn insert_picture(&mut self, sheet: SheetId, path: &Path) -> EngineResult<()> {
        let data =
            variance_render::picture::embeddable(&variance_io::fs::read(path)?).ok_or_else(|| {
                other(
                    "the picture must be an SVG, EMF, WMF, PNG, JPEG, GIF, BMP, TIFF, TGA, ICO or PCX file",
                )
            })?;
        let (pw, ph) = variance_render::picture::header(&data)
            .map_or((200.0, 150.0), |(w, h, _)| (w as f32 * 0.75, h as f32 * 0.75));
        let s = (300.0 / pw.max(1.0)).min(1.0);
        let image = Annotation::Image {
            x: 20.0,
            y: 20.0,
            w: pw * s,
            h: ph * s,
            data,
            border: false,
            crop: [0.0; 4],
            quarter_turns: 0,
        };
        match self.project.sheet(sheet).map(variance_core::Sheet::kind) {
            Some(SheetKind::Graph) => {
                self.edit_graph(sheet, "Import picture", |g| g.annotations.push(image))
            }
            Some(SheetKind::Layout) => {
                self.edit_layout(sheet, "Import picture", |l| l.annotations.push(image))
            }
            _ => Err(other("pictures are placed on graphs and layouts")),
        }
    }
}

/// Rows and columns of an imported grid.
fn grid_size(grid: &[Vec<String>]) -> (usize, usize) {
    (grid.len(), grid.iter().map(Vec::len).max().unwrap_or(0))
}

/// Clears a block of a table: `size` rows and grid columns from `at` (row, grid column;
/// grid column 0 holds the row titles); with an unknown size (0, 0), everything from `at` to
/// the end of the table.
fn clear_block(t: &mut DataTable, row: usize, col: usize, size: (usize, usize)) {
    use variance_core::table::GridCol;
    let cols = t.grid_columns();
    let (rows_end, cols_end) = if size == (0, 0) {
        (t.n_rows, cols.len())
    } else {
        ((row + size.0).min(t.n_rows), (col + size.1).min(cols.len()))
    };
    for &gc in cols.iter().take(cols_end).skip(col) {
        for r in row..rows_end {
            if gc == GridCol::RowTitle {
                if let Some(title) = t.row_titles.get_mut(r) {
                    title.clear();
                }
            } else if let Some(cell) = t.cell_mut(gc, r) {
                *cell = Cell::default();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn renaming_never_deletes_the_project() {
        use crate::Session;
        let dir = std::env::temp_dir().join(format!("var_rename_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Session::default();
        s.save(Some(&dir.join("project.var"))).unwrap();
        // Same name typed without its extension.
        s.rename_file(&dir.join("project")).unwrap();
        assert!(dir.join("project.var").exists());
        // Another case of the same name.
        s.rename_file(&dir.join("Project.var")).unwrap();
        assert!(dir.join("Project.var").exists());
        // A real rename removes the previous file.
        s.rename_file(&dir.join("renamed.var")).unwrap();
        assert!(dir.join("renamed.var").exists());
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).collect();
        assert_eq!(left.len(), 1, "{left:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    use crate::Session;
    use crate::session::NewTable;
    use variance_core::params::ParamSet;
    use variance_core::{SheetKind, TableKind};
    use variance_io::import::ImportOptions;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("var_ops_{}_{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn merge_family_copy_and_documents() {
        let dir = temp("merge");
        let mut a = Session::default();
        let (t, _) = a
            .new_table("Data 1", &NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) })
            .unwrap();
        a.add_analysis("anova1", t, None, &[], &ParamSet::new()).unwrap();
        let other_path = dir.join("other.var");
        a.save_copy(&other_path).unwrap();
        assert!(a.path.is_none(), "a copy does not change the project file");
        // Merging the copy doubles the sheets with unique names and consistent links.
        let before = a.project.sheets.len();
        let created = a.merge(&other_path).unwrap();
        assert_eq!(created.len(), before);
        assert_eq!(a.project.sheets.len(), 2 * before);
        let merged_results = created
            .iter()
            .find(|id| a.project.sheet(**id).unwrap().kind() == SheetKind::Results)
            .unwrap();
        let input = a.project.sheet(*merged_results).unwrap().as_results().unwrap().input;
        assert!(created.contains(&input), "merged analyses analyse the merged tables");
        assert_ne!(a.project.sheet(input).unwrap().name, "Data 1");
        // A family saved alone, as template.
        let fam_path = dir.join("linked-sheets.vart");
        a.save_family(input, &fam_path, true).unwrap();
        let fam = variance_io::project::open(&fam_path).unwrap();
        assert_eq!(fam.sheets.len(), before);
        assert!(fam.sheets.iter().filter_map(|s| s.as_table()).all(|t| t.used_rows() == 0));
        // Multi-page PDF and Office documents.
        let ids: Vec<_> = a.project.sheets.iter().map(|s| s.id).collect();
        assert!(a.document_pdf(&ids).starts_with(b"%PDF"));
        let items = a.office_items(&ids).unwrap();
        assert!(items.len() >= ids.len());
        assert!(!a.compatibility_report().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn linked_tables_follow_their_file() {
        let dir = temp("link");
        let csv = dir.join("data.csv");
        std::fs::write(&csv, "A,B\n1,2\n3,4\n").unwrap();
        let mut s = Session::default();
        let (t, _) = s
            .new_table("Data 1", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
            .unwrap();
        s.import_linked(t, &csv, 0, 1, &ImportOptions::default()).unwrap();
        assert_eq!(s.project.table(t, None).unwrap().value(0, 0, 1), Some(3.0));
        assert!(s.refresh_links().is_empty(), "unchanged file");
        // The file changes: the next refresh imports it again.
        std::fs::write(&csv, "A,B\n10,20\n30,40\n").unwrap();
        if let Some(l) =
            s.project.sheet_mut(t).and_then(|x| x.as_table_mut()).and_then(|x| x.link.as_mut())
        {
            l.modified = 0; // file systems may keep the same second
        }
        let msgs = s.refresh_links();
        assert_eq!(msgs.len(), 1, "{msgs:?}");
        assert_eq!(s.project.table(t, None).unwrap().value(0, 0, 1), Some(30.0));
        s.break_link(t).unwrap();
        assert!(s.project.table(t, None).unwrap().link.is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_linked_insertion_keeps_the_rest_of_the_table() {
        let dir = temp("block");
        let csv = dir.join("block.csv");
        std::fs::write(
            &csv,
            "1,2
3,4
5,6
",
        )
        .unwrap();
        let mut s = Session::default();
        let (t, _) = s
            .new_table("Data 1", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
            .unwrap();
        // A value above the block, then the file pasted at row 2, column A.
        s.edit_table(t, "Edit", |tb| {
            tb.set_number(variance_core::table::GridCol::Y(0, 0), 0, 99.0);
        })
        .unwrap();
        s.import_linked(t, &csv, 1, 1, &ImportOptions::default()).unwrap();
        assert_eq!(s.project.table(t, None).unwrap().link.as_ref().map(|l| l.size), Some((3, 2)));
        // The file shrinks: the old block is cleared, the value above it stays.
        std::fs::write(
            &csv, "7,8
",
        )
        .unwrap();
        s.update_link(t).unwrap();
        let tb = s.project.table(t, None).unwrap();
        assert_eq!(tb.value(0, 0, 0), Some(99.0));
        assert_eq!(tb.value(0, 0, 1), Some(7.0));
        assert_eq!(tb.value(0, 0, 2), None);
        assert_eq!(tb.value(1, 0, 3), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn tables_created_from_a_file_are_rebuilt_when_it_changes() {
        let dir = temp("whole");
        let csv = dir.join("assay.csv");
        std::fs::write(&csv, "Dose,Control\n1,2\n2,4\n").unwrap();
        let mut s = Session::default();
        let id = s.import_new(&csv, TableKind::XY, &ImportOptions::default(), false).unwrap();
        s.link_whole_table(id, &csv, &ImportOptions::default()).unwrap();
        std::fs::write(&csv, "Dose,Treated\n1,5\n2,7\n3,9\n").unwrap();
        if let Some(l) =
            s.project.sheet_mut(id).and_then(|x| x.as_table_mut()).and_then(|x| x.link.as_mut())
        {
            l.modified = 0;
        }
        assert_eq!(s.refresh_links().len(), 1);
        let t = s.project.table(id, None).unwrap();
        assert_eq!(t.datasets[0].title, "Treated");
        assert_eq!(t.x_value(2), Some(3.0));
        assert!(t.link.as_ref().is_some_and(|l| l.whole_table));
        let _ = std::fs::remove_dir_all(dir);
    }
}
