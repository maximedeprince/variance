//! Stand-in for the file dialogs (`rfd`) in the browser, with the same names so that the
//! commands compile unchanged. A file is opened with the dialog of the browser, which answers
//! later (see [`super::files`]); a file is saved by downloading it under the name typed.

use std::path::{Path, PathBuf};
use variance_engine::io::fs::DOWNLOADS;

/// A file dialog.
#[derive(Default)]
pub struct FileDialog {
    /// Extensions of each file type, the first type being the one proposed.
    filters: Vec<Vec<String>>,
    /// File name proposed.
    file_name: String,
}

impl FileDialog {
    /// A new dialog.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a file type.
    #[must_use]
    pub fn add_filter(mut self, _name: impl Into<String>, extensions: &[impl ToString]) -> Self {
        self.filters.push(extensions.iter().map(ToString::to_string).collect());
        self
    }

    /// Sets the folder it opens in: the browser chooses it.
    #[must_use]
    pub fn set_directory(self, _path: impl AsRef<Path>) -> Self {
        self
    }

    /// Sets the proposed file name.
    #[must_use]
    pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
        self.file_name = name.into();
        self
    }

    /// Chooses a file to open. The first call opens the browser's dialog and returns `None`;
    /// the request is made again when the file has arrived.
    pub fn pick_file(self) -> Option<PathBuf> {
        super::files::choose(self.filters.first().map_or(&[], Vec::as_slice))
    }

    /// Chooses a folder to write several files in: always the browser's downloads.
    #[expect(clippy::unused_self, reason = "the same method as the desktop crate it stands in for")]
    #[expect(clippy::unnecessary_wraps, reason = "the desktop dialog can be cancelled")]
    pub fn pick_folder(self) -> Option<PathBuf> {
        Some(PathBuf::from(DOWNLOADS))
    }

    /// Asks for the name of a file to save, whose extension chooses the format when there are
    /// several.
    pub fn save_file(self) -> Option<PathBuf> {
        let extensions: Vec<String> = self.filters.concat();
        let list: Vec<String> = extensions.iter().map(|e| format!(".{e}")).collect();
        let question = format!("{} ({})", crate::i18n::tr("File name"), list.join(", "));
        let name =
            match web_sys::window()?.prompt_with_message_and_default(&question, &self.file_name) {
                Ok(answer) => answer?,
                // A browser without questions: the proposed name.
                Err(_) => self.file_name,
            };
        Some(PathBuf::from(with_extension(&name, &extensions)))
    }
}

/// `name` made safe, with the first of `extensions` unless it already has one of them.
fn with_extension(name: &str, extensions: &[String]) -> String {
    let name = variance_engine::safe_file_name(name);
    let known = Path::new(&name)
        .extension()
        .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)));
    match extensions.first() {
        Some(first) if !known => format!("{name}.{first}"),
        _ => name,
    }
}
