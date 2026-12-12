//! Native project files: a zip container with `manifest.json` and `project.json`.

use crate::{IoError, IoResult};
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, Write};
use std::path::Path;
use variance_core::{APP_NAME, APP_VERSION, Project, SheetContent};

/// File extension of projects.
pub const PROJECT_EXTENSION: &str = "var";
/// File extension of templates.
pub const TEMPLATE_EXTENSION: &str = "vart";
/// Current file format version.
pub const FORMAT_VERSION: u32 = 1;

/// Metadata stored in `manifest.json` inside a project archive.
#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    application: String,
    version: String,
    format: u32,
    template: bool,
}

/// Writes a project to any seekable writer.
///
/// # Errors
///
/// [`IoError::Io`] on write failures, or [`IoError::Format`] if JSON serialization or the zip
/// archive fails.
pub fn write_project<W: Write + Seek>(
    project: &Project,
    writer: W,
    template: bool,
) -> IoResult<()> {
    let mut zip = zip::ZipWriter::new(writer);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let manifest = Manifest {
        application: APP_NAME.into(),
        version: APP_VERSION.into(),
        format: FORMAT_VERSION,
        template,
    };
    zip.start_file("manifest.json", options)?;
    zip.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;
    let mut p = project.clone();
    p.meta.saved_by = format!("{APP_NAME} {APP_VERSION}");
    p.meta.modified = now();
    if p.meta.created == 0 {
        p.meta.created = p.meta.modified;
    }
    if template {
        make_template(&mut p);
    }
    zip.start_file("project.json", options)?;
    zip.write_all(serde_json::to_vec(&p)?.as_slice())?;
    zip.finish()?;
    Ok(())
}

/// Reads a project from any seekable reader.
///
/// # Errors
///
/// [`IoError::Io`] on read failures, [`IoError::TooNew`] if the archive's format version is
/// newer than [`FORMAT_VERSION`], or [`IoError::Format`] if the archive or JSON is invalid.
pub fn read_project<R: Read + Seek>(reader: R) -> IoResult<Project> {
    let mut zip = zip::ZipArchive::new(reader)?;
    let manifest: Manifest = {
        let mut f = zip
            .by_name("manifest.json")
            .map_err(|_| IoError::Format("not a Variance project (manifest missing)".into()))?;
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        serde_json::from_str(&s)?
    };
    if manifest.format > FORMAT_VERSION {
        return Err(IoError::TooNew(manifest.version));
    }
    let mut f =
        zip.by_name("project.json").map_err(|_| IoError::Format("project data missing".into()))?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    let mut p: Project = serde_json::from_str(&s)?;
    // Repair identifiers if needed.
    let max = p.sheets.iter().map(|s| s.id.0).max().unwrap_or(0);
    p.next_id = p.next_id.max(max + 1);
    Ok(p)
}

/// Saves a project to a file (atomically: written to a temporary file then renamed).
///
/// # Errors
///
/// [`IoError::Io`] if creating, syncing, reading back or renaming the file fails, or
/// [`IoError::Format`] if serialization fails.
pub fn save(project: &Project, path: &Path) -> IoResult<()> {
    if path.extension().is_some_and(|e| {
        e.eq_ignore_ascii_case("prism")
            || e.eq_ignore_ascii_case("prismt")
            || e.eq_ignore_ascii_case("pzf")
            || e.eq_ignore_ascii_case("pzt")
    }) {
        return Err(IoError::Format(
            "Variance does not write Prism files. Save the project as a .var file.".into(),
        ));
    }
    let template = path.extension().is_some_and(|e| e.eq_ignore_ascii_case(TEMPLATE_EXTENSION));
    write_checked(project, path, template)
}

/// Writes the project file: the previous version is replaced only by a complete file, on disk,
/// that opens.
#[cfg(not(target_arch = "wasm32"))]
fn write_checked(project: &Project, path: &Path, template: bool) -> IoResult<()> {
    let tmp = path.with_extension("var.tmp");
    let written = (|| -> IoResult<()> {
        let file = std::fs::File::create(&tmp)?;
        let mut w = std::io::BufWriter::new(file);
        write_project(project, &mut w, template)?;
        let file = w.into_inner().map_err(|e| IoError::Io(e.into_error()))?;
        file.sync_all()?;
        drop(file);
        read_project(std::io::BufReader::new(std::fs::File::open(&tmp)?))?;
        Ok(())
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Writes the project file in memory, once it is complete and opens.
#[cfg(target_arch = "wasm32")]
fn write_checked(project: &Project, path: &Path, template: bool) -> IoResult<()> {
    let mut w = std::io::Cursor::new(Vec::new());
    write_project(project, &mut w, template)?;
    let bytes = w.into_inner();
    read_project(std::io::Cursor::new(bytes.as_slice()))?;
    crate::fs::write(path, bytes)?;
    Ok(())
}

/// A project loaded from disk and any information about its conversion.
pub struct OpenedProject {
    /// The project available for editing.
    pub project: Project,
    /// What was imported from a third-party file, including skipped material.
    pub import_notice: Option<String>,
}

/// Opens a Variance project, an XML exchange file, or the data in a Prism archive.
///
/// # Errors
///
/// [`IoError::Io`] if reading the file fails, [`IoError::TooNew`] for a newer native format,
/// or [`IoError::Format`] if the file content is invalid.
pub fn open(path: &Path) -> IoResult<Project> {
    Ok(open_with_report(path)?.project)
}

/// Opens a project file and returns a report for a Prism (`.prism` or `.pzfx`) import.
///
/// # Errors
///
/// Returns the same errors as [`open`].
pub fn open_with_report(path: &Path) -> IoResult<OpenedProject> {
    let ext =
        path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if ext == "pzf" || ext == "pzt" {
        return Err(IoError::Format(
            "Legacy binary .pzf/.pzt Prism files cannot be read directly. \
             In GraphPad Prism, save a copy as .pzfx or .prism first."
                .into(),
        ));
    }
    if ext == "prism" || ext == "prismt" {
        return crate::prism::read(crate::fs::open(path)?);
    }
    if ext == "pzfx" || ext == "xml" {
        let text = crate::fs::read_to_string(path)?;
        return crate::xml::import_xml_with_report(&text, ext == "pzfx");
    }
    let project = read_project(crate::fs::open(path)?)?;
    Ok(OpenedProject { project, import_notice: None })
}

/// Clears data values (keeps structure, analyses and graphs) to make a template.
pub fn make_template(p: &mut Project) {
    for s in &mut p.sheets {
        match &mut s.content {
            SheetContent::Data(t) => t.clear_values(),
            SheetContent::Results(r) => r.book = None,
            _ => {}
        }
    }
}

/// Current Unix timestamp in seconds (0 if the system clock precedes the Unix epoch).
fn now() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use variance_core::table::{DataTable, GridCol, TableKind, YFormat};

    #[test]
    fn roundtrip() {
        let mut p = Project::new();
        let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 2, 1, 3);
        t.set_text(GridCol::Y(0, 1), 2, "4.5");
        let id = p.add_sheet("Data 1", SheetContent::Data(t)).unwrap();
        let mut buf = Cursor::new(Vec::new());
        write_project(&p, &mut buf, false).unwrap();
        buf.set_position(0);
        let back = read_project(buf).unwrap();
        assert_eq!(back.sheet(id).unwrap().as_table().unwrap().value(0, 1, 2), Some(4.5));
        // Template clears values.
        let mut buf = Cursor::new(Vec::new());
        write_project(&p, &mut buf, true).unwrap();
        buf.set_position(0);
        let tpl = read_project(buf).unwrap();
        assert_eq!(tpl.sheet(id).unwrap().as_table().unwrap().value(0, 1, 2), None);
    }
}
