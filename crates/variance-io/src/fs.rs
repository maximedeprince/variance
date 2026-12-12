//! The files Variance reads and writes: those of the file system on the desktop, files held
//! in memory in the browser, where a page cannot reach the disk.
//!
//! In the browser, the application puts here the files that the user hands to the page
//! (`insert`), and passes on as downloads those that Variance writes for the user
//! (`take_written`).

#[cfg(not(target_arch = "wasm32"))]
pub use std::fs::{read, read_to_string, write};

/// Opens a file to read it piece by piece.
///
/// # Errors
///
/// The file does not exist or cannot be opened.
#[cfg(not(target_arch = "wasm32"))]
pub fn open(path: &std::path::Path) -> std::io::Result<std::io::BufReader<std::fs::File>> {
    std::fs::File::open(path).map(std::io::BufReader::new)
}

#[cfg(target_arch = "wasm32")]
pub use memory::{DOWNLOADS, insert, open, read, read_to_string, take_written, write};

/// Files held in memory (also built for the tests of the desktop).
#[cfg(any(target_arch = "wasm32", test))]
mod memory {
    use std::collections::BTreeMap;
    use std::io::{Cursor, Error, ErrorKind, Result};
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, MutexGuard, PoisonError};

    /// Folder standing for the browser's downloads, for exports of several files.
    pub const DOWNLOADS: &str = "Downloads";

    /// Every file, by path.
    static FILES: Mutex<BTreeMap<PathBuf, Vec<u8>>> = Mutex::new(BTreeMap::new());
    /// Files written for the user and not yet passed on, in order.
    static WRITTEN: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

    /// Locks `m`, even after a panic elsewhere (the files are never left half written).
    fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
        m.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether `path` is a file of the user: a bare name, or a file of [`DOWNLOADS`].
    fn is_for_user(path: &Path) -> bool {
        path.parent().is_some_and(|p| p == Path::new("") || p == Path::new(DOWNLOADS))
    }

    /// Adds a file handed over by the user.
    pub fn insert(path: PathBuf, contents: Vec<u8>) {
        lock(&FILES).insert(path, contents);
    }

    /// Reads a whole file.
    ///
    /// # Errors
    ///
    /// The file was neither handed over nor written since the page was opened.
    pub fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
        let path = path.as_ref();
        lock(&FILES).get(path).cloned().ok_or_else(|| {
            let name = path.display();
            Error::new(ErrorKind::NotFound, format!("{name}: open this file again from the disk"))
        })
    }

    /// Reads a whole UTF-8 text file.
    ///
    /// # Errors
    ///
    /// As [`read`], or the file is not UTF-8 text.
    pub fn read_to_string(path: impl AsRef<Path>) -> Result<String> {
        String::from_utf8(read(path)?).map_err(|e| Error::new(ErrorKind::InvalidData, e))
    }

    /// Opens a file to read it piece by piece.
    ///
    /// # Errors
    ///
    /// As [`read`].
    pub fn open(path: &Path) -> Result<Cursor<Vec<u8>>> {
        read(path).map(Cursor::new)
    }

    /// Writes a whole file, to be passed on to the user when it is one of theirs.
    ///
    /// # Errors
    ///
    /// Never: the signature is that of `std::fs::write`.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(clippy::unnecessary_wraps, reason = "the signature of std::fs::write")
    )]
    pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> Result<()> {
        let path = path.as_ref();
        lock(&FILES).insert(path.to_path_buf(), contents.as_ref().to_vec());
        if is_for_user(path) {
            let mut written = lock(&WRITTEN);
            written.retain(|p| p != path);
            written.push(path.to_path_buf());
        }
        Ok(())
    }

    /// Takes the next file written for the user: its name and its contents.
    pub fn take_written() -> Option<(String, Vec<u8>)> {
        let path = {
            let mut written = lock(&WRITTEN);
            if written.is_empty() {
                return None;
            }
            written.remove(0)
        };
        let name = path.file_name()?.to_string_lossy().into_owned();
        Some((name, read(&path).ok()?))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn files_of_the_user_are_passed_on_once() {
            insert("given.csv".into(), b"A,B".to_vec());
            assert_eq!(read_to_string("given.csv").unwrap(), "A,B");
            assert!(take_written().is_none(), "a file handed over is not sent back");

            write("project.var", b"first").unwrap();
            write("Variance/autosave/project.var", b"internal").unwrap();
            write(Path::new(DOWNLOADS).join("graph.pdf"), b"pdf").unwrap();
            write("project.var", b"second").unwrap();
            assert_eq!(take_written(), Some(("graph.pdf".into(), b"pdf".to_vec())));
            assert_eq!(take_written(), Some(("project.var".into(), b"second".to_vec())));
            assert!(take_written().is_none());
            let internal = open(Path::new("Variance/autosave/project.var")).unwrap();
            assert_eq!(internal.into_inner(), b"internal");
            assert_eq!(read("missing.csv").unwrap_err().kind(), ErrorKind::NotFound);
        }
    }
}
