//! Opening, saving, resetting and backing up project files.

use super::{EngineResult, Session, other};
use std::path::{Path, PathBuf};
use variance_core::{Project, SheetKind};

impl Session {
    /// Replaces the project by a new empty one.
    pub fn new_project(&mut self) {
        self.project = Project::new();
        self.path = None;
        self.dirty = false;
        self.undo.clear();
        self.current = None;
    }

    /// Opens a project file.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Io`] if reading or parsing the file fails.
    pub fn open(&mut self, path: &Path) -> EngineResult<()> {
        self.open_with_report(path).map(|_| ())
    }

    /// Opens a project file and returns any notice about content omitted during import.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Io`] if reading or parsing the file fails.
    pub fn open_with_report(&mut self, path: &Path) -> EngineResult<Option<String>> {
        let opened = variance_io::project::open_with_report(path)?;
        self.project = opened.project;
        self.path = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("var")) {
            Some(path.to_path_buf())
        } else {
            None
        };
        self.dirty = false;
        self.undo.clear();
        self.recalc_all();
        self.current = self
            .sheets(SheetKind::Data)
            .first()
            .copied()
            .or_else(|| self.project.sheets.first().map(|s| s.id));
        self.prefs.add_recent(&path.to_string_lossy());
        Ok(opened.import_notice)
    }

    /// Saves to `path` (or to the current path).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] when no path is known, or
    /// [`super::EngineError::Io`] if writing the file fails.
    pub fn save(&mut self, path: Option<&Path>) -> EngineResult<()> {
        let target = path
            .map(Path::to_path_buf)
            .or_else(|| self.path.clone())
            .ok_or_else(|| other("choose a file name"))?;
        let target =
            if target.extension().is_none() { target.with_extension("var") } else { target };
        variance_io::project::save(&self.project, &target)?;
        if !target.extension().is_some_and(|e| e.eq_ignore_ascii_case("vart")) {
            self.path = Some(target.clone());
            self.dirty = false;
        }
        self.prefs.add_recent(&target.to_string_lossy());
        Ok(())
    }

    /// Writes an automatic backup copy (used for crash recovery).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Io`] if creating the backup folder or saving fails.
    pub fn autosave(&self, folder: &Path) -> EngineResult<PathBuf> {
        std::fs::create_dir_all(folder)?;
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map_or_else(|| "Untitled".to_string(), |s| s.to_string_lossy().to_string());
        let target = folder.join(format!("{name}.autosave.var"));
        variance_io::project::save(&self.project, &target)?;
        Ok(target)
    }
}
