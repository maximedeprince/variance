//! Stand-in for the system clipboard (`arboard`) in the browser, with the same names so that
//! the commands compile unchanged. A page cannot read or write the clipboard at any moment as
//! a desktop program does: every call reports that the clipboard is not available.

use std::borrow::Cow;

/// The clipboard is not available.
#[derive(Debug)]
pub struct Error;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the clipboard is not available in the browser")
    }
}

/// An RGBA picture, as `arboard` exchanges them.
pub struct ImageData<'a> {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// RGBA bytes, row by row.
    pub bytes: Cow<'a, [u8]>,
}

/// The system clipboard, never available in the browser.
pub struct Clipboard;

#[expect(clippy::unused_self, reason = "the same methods as the desktop crate it stands in for")]
impl Clipboard {
    /// Opens the clipboard.
    ///
    /// # Errors
    ///
    /// Always: there is no system clipboard in the browser.
    pub fn new() -> Result<Self, Error> {
        Err(Error)
    }

    /// Reads a text.
    ///
    /// # Errors
    ///
    /// Always: there is no system clipboard in the browser.
    pub fn get_text(&mut self) -> Result<String, Error> {
        Err(Error)
    }

    /// Writes a text.
    ///
    /// # Errors
    ///
    /// Always: there is no system clipboard in the browser.
    pub fn set_text(&mut self, _text: String) -> Result<(), Error> {
        Err(Error)
    }

    /// Reads a picture.
    ///
    /// # Errors
    ///
    /// Always: there is no system clipboard in the browser.
    pub fn get_image(&mut self) -> Result<ImageData<'static>, Error> {
        Err(Error)
    }

    /// Writes a picture.
    ///
    /// # Errors
    ///
    /// Always: there is no system clipboard in the browser.
    pub fn set_image(&mut self, _image: ImageData<'_>) -> Result<(), Error> {
        Err(Error)
    }
}
