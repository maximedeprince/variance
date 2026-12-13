//! Opening documents named by project content requires a checked target and user confirmation.

use std::io;
use std::path::{Path, PathBuf};
use variance_core::project::Attachment;

fn denied(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, reason)
}

/// A link found in an info sheet. A local document requires confirmation before opening.
#[derive(Debug)]
pub enum NoteLink {
    /// External address with a web, FTP or mail scheme.
    External(String),
    /// Absolute, decoded path displayed to the user.
    Document(PathBuf),
}

/// Parses the address once, before passing anything to the platform's URL handler.
///
/// # Errors
///
/// Rejects unsupported schemes, network file URLs and unsupported local file types.
pub fn note_link(address: &str) -> io::Result<NoteLink> {
    let (scheme, rest) = address.split_once(':').ok_or_else(|| denied("Invalid link address."))?;
    let scheme = scheme.to_ascii_lowercase();
    match scheme.as_str() {
        "https" | "http" | "ftp" | "mailto" => Ok(NoteLink::External(format!("{scheme}:{rest}"))),
        #[cfg(all(not(target_arch = "wasm32"), any(unix, windows)))]
        "file" => {
            let url =
                url::Url::parse(address).map_err(|_| denied("Invalid local file address."))?;
            // Counted in the address itself: parsing drops the extra slashes of
            // `file:////server/…`, which would then pass for a local path outside Windows.
            let slashes = rest.chars().take_while(|c| matches!(c, '/' | '\\')).count();
            if url.host().is_some() || slashes > 3 {
                return Err(denied("Opening files on network shares is blocked."));
            }
            if url.query().is_some() || url.fragment().is_some() {
                return Err(denied("Invalid local file address."));
            }
            let path = url.to_file_path().map_err(|()| denied("Invalid local file address."))?;
            check_path(&path)?;
            Ok(NoteLink::Document(path))
        }
        _ => Err(denied("This link type cannot be opened here.")),
    }
}

fn check_path(path: &Path) -> io::Result<()> {
    use std::path::Component;
    let text = path.to_string_lossy();
    if !path.is_absolute() || text.starts_with("//") || text.starts_with(r"\\") {
        return Err(denied("Opening files on network shares is blocked."));
    }
    for part in path.components() {
        match part {
            Component::Normal(name) => check_name(&name.to_string_lossy())?,
            Component::ParentDir => return Err(denied("Invalid local file address.")),
            _ => {}
        }
    }
    document_type(path)?;
    Ok(())
}

fn check_name(name: &str) -> io::Result<()> {
    if name.chars().any(|c| {
        c.is_control()
            || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    }) || name.ends_with(['.', ' '])
    {
        return Err(denied("Invalid document name."));
    }
    #[cfg(windows)]
    {
        let stem = name.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
        if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
            || stem.strip_prefix("COM").or_else(|| stem.strip_prefix("LPT")).is_some_and(|n| {
                n.len() == 1 && n.as_bytes()[0].is_ascii_digit() || matches!(n, "¹" | "²" | "³")
            })
        {
            return Err(denied("Invalid document name."));
        }
    }
    Ok(())
}

/// Limit system handlers to ordinary document, data, image and media formats.
fn document_type(path: &Path) -> io::Result<String> {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or_default().to_ascii_lowercase();
    let supported = [
        "pdf", "txt", "md", "rtf", "doc", "docx", "odt", "xls", "xlsx", "ods", "ppt", "pptx",
        "odp", "csv", "tsv", "json", "xml", "var", "vart", "prism", "pzfx", "png", "jpeg", "jpg",
        "bmp", "gif", "tif", "tiff", "webp", "wav", "mp3", "m4a", "ogg", "flac", "aiff", "mp4",
        "mov", "webm", "zip",
    ];
    if supported.contains(&ext.as_str()) {
        Ok(ext)
    } else {
        Err(denied("This file type cannot be opened from a project."))
    }
}

fn check_header(bytes: &[u8]) -> io::Result<()> {
    if [
        b"MZ".as_slice(),
        b"#!",
        b"\x7fELF",
        b"\xfe\xed\xfa\xce",
        b"\xce\xfa\xed\xfe",
        b"\xfe\xed\xfa\xcf",
        b"\xcf\xfa\xed\xfe",
        b"\xca\xfe\xba\xbe",
        b"\xca\xfe\xba\xbf",
        b"\xbe\xba\xfe\xca",
        b"\xbf\xba\xfe\xca",
    ]
    .iter()
    .any(|header| bytes.starts_with(header))
    {
        return Err(denied("Opening executable files from a project is blocked."));
    }
    Ok(())
}

// A network volume can also appear under a drive letter or a local mount point.
#[cfg(windows)]
fn local_volume(path: &Path) -> io::Result<bool> {
    use std::os::windows::process::CommandExt;
    use std::path::{Component, Prefix};
    use std::process::{Command, Stdio};
    let Some(Component::Prefix(prefix)) = path.components().next() else { return Ok(false) };
    let Prefix::Disk(letter) = prefix.kind() else { return Ok(false) };
    let script = format!("([IO.DriveInfo]::new('{}')).DriveType", char::from(letter));
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(0x0800_0000)
        .stdin(Stdio::null())
        .output()?;
    Ok(output.status.success()
        && matches!(output.stdout.trim_ascii(), b"Fixed" | b"Removable" | b"CDRom" | b"Ram"))
}

#[cfg(target_os = "macos")]
fn local_volume(path: &Path) -> io::Result<bool> {
    let mount = nix::sys::statfs::statfs(path)?;
    Ok(mount.flags().contains(nix::mount::MntFlags::MNT_LOCAL))
}

#[cfg(target_os = "linux")]
fn local_volume(path: &Path) -> io::Result<bool> {
    // findmnt reads the process's mount namespace, including bind mounts. Restrict explicit
    // project links to known local filesystems. In particular a FUSE mount can be remote.
    let output = std::process::Command::new("findmnt")
        .args(["--noheadings", "--output", "FSTYPE", "--target"])
        .arg(path)
        .output()?;
    Ok(output.status.success()
        && matches!(
            output.stdout.trim_ascii(),
            b"ext2"
                | b"ext3"
                | b"ext4"
                | b"xfs"
                | b"btrfs"
                | b"zfs"
                | b"tmpfs"
                | b"overlay"
                | b"exfat"
                | b"vfat"
                | b"ntfs"
                | b"ntfs3"
                | b"f2fs"
                | b"bcachefs"
                | b"jfs"
                | b"reiserfs"
                | b"udf"
                | b"iso9660"
                | b"squashfs"
                | b"erofs"
        ))
}

/// Opens a confirmed, regular, local document. Rechecks its type on disk after confirmation.
///
/// # Errors
///
/// Returns an error if the path is unsafe, unreadable, or has no available opener.
pub fn open_document(path: &Path) -> io::Result<()> {
    use std::io::Read;
    check_path(path)?;
    // On Windows this only inspects the drive letter, before any access to a mapped drive.
    #[cfg(windows)]
    if !local_volume(path)? {
        return Err(denied("The file must be on a recognized local volume."));
    }
    // Check components in order, before following any link to another volume or share.
    let mut current = PathBuf::new();
    for part in path.components() {
        current.push(part);
        if !matches!(part, std::path::Component::Normal(_)) {
            continue;
        }
        let meta = std::fs::symlink_metadata(&current)?;
        #[cfg(windows)]
        let link = std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0;
        #[cfg(not(windows))]
        let link = meta.is_symlink();
        if link {
            return Err(denied("Opening file system links from a project is blocked."));
        }
    }
    // statfs/findmnt can resolve symbolic links. Inspect the path components before asking
    // which filesystem holds the document.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    if !local_volume(path)? {
        return Err(denied("The file must be on a recognized local volume."));
    }
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(denied("Only regular documents can be opened from a project."));
    }
    #[cfg(unix)]
    if std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()) & 0o111 != 0 {
        return Err(denied("Opening executable files from a project is blocked."));
    }
    let mut header = Vec::new();
    std::fs::File::open(path)?.take(4).read_to_end(&mut header)?;
    check_header(&header)?;
    crate::system::open_path(path)
}

/// Checks an attachment before confirmation and returns its file extension for display.
///
/// # Errors
///
/// Rejects unsafe names, file types and executable content.
pub fn attachment_type(attachment: &Attachment) -> io::Result<String> {
    check_name(&attachment.name)?;
    check_header(&attachment.data)?;
    document_type(Path::new(&attachment.name))
}

/// Opens a confirmed attachment in its default application (downloads it in the browser).
///
/// # Errors
///
/// Returns an error if checking, writing or opening the document fails.
pub fn open_attachment(attachment: &Attachment) -> io::Result<PathBuf> {
    let ext = attachment_type(attachment)?;
    #[cfg(target_arch = "wasm32")]
    {
        let _ = ext;
        let path = PathBuf::from(&attachment.name);
        variance_io::fs::write(&path, &attachment.data)?;
        Ok(path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::io::Write;
        // A distinct, private file for each open: another project's attachment may have the
        // same name and the external reader may still be using the previous document.
        let mut file =
            tempfile::Builder::new().prefix("variance-").suffix(&format!(".{ext}")).tempfile()?;
        file.write_all(&attachment.data)?;
        let path = file.into_temp_path().keep().map_err(|e| e.error)?;
        if let Err(error) = crate::system::open_path(&path) {
            let _ = std::fs::remove_file(&path);
            return Err(error);
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_core::SheetId;

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn note_links_distinguish_documents_from_web_addresses() {
        assert!(matches!(note_link("HTTPS://example.org/a.pdf"), Ok(NoteLink::External(_))));
        let local = if cfg!(windows) {
            "file:///C:/study%20notes.pdf"
        } else {
            "file:///study%20notes.pdf"
        };
        let NoteLink::Document(path) = note_link(local).unwrap() else {
            panic!("expected local path")
        };
        assert_eq!(path.file_name().unwrap(), "study notes.pdf");
        for address in [
            "file://server/reports/data.pdf",
            "file:////server/reports/data.pdf",
            r"file:///\server/reports/data.pdf",
            r"file:\\server\reports\data.pdf",
            "file:///C:/study.%65xe",
            "file:///C:/study.pdf?mode=open",
            "custom:report",
        ] {
            assert!(note_link(address).is_err(), "{address}");
        }
    }

    #[test]
    fn attachment_validation_precedes_extraction() {
        let mut a = Attachment {
            sheet: SheetId(1),
            name: "Study report.PDF".into(),
            data: b"%PDF-1.7".as_slice().into(),
        };
        assert_eq!(attachment_type(&a).unwrap(), "pdf");
        for name in [
            "notes.pdf.cmd",
            "../notes.pdf",
            r"\\server\share\notes.pdf",
            "notes.pdf.",
            "notes.pdf:extra.txt",
        ] {
            a.name = name.into();
            assert_eq!(open_attachment(&a).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        }
        a.name = "voice.wav".into();
        a.data = b"\x7fELF".as_slice().into();
        assert!(attachment_type(&a).is_err());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn document_content_is_checked_after_confirmation() {
        use std::io::Write;
        let mut file = tempfile::Builder::new().suffix(".pdf").tempfile().unwrap();
        file.write_all(b"\x7fELF").unwrap();
        let path = file.into_temp_path();
        #[cfg(unix)]
        let checked = std::fs::canonicalize(&path).unwrap();
        #[cfg(not(unix))]
        let checked = path.to_path_buf();
        let err = open_document(&checked).unwrap_err();
        assert_eq!(err.to_string(), "Opening executable files from a project is blocked.");
    }
}
