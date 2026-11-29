//! Calls R (`Rscript validation/r/reference.R <cases> <results>`).

use std::path::{Path, PathBuf};
use std::process::Command;

/// Root of the repository (two levels above this crate).
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The reference script.
pub fn script() -> PathBuf {
    repo_root().join("validation").join("r").join("reference.R")
}

/// Finds the newest `R-*/bin/Rscript.exe` under a Windows installation directory.
fn newest_rscript(base: &Path) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(base)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("R-")))
        .collect();
    dirs.sort();
    dirs.into_iter().rev().map(|d| d.join("bin").join("Rscript.exe")).find(|p| p.exists())
}

/// Path of Rscript: `VARIANCE_RSCRIPT`, then `Rscript` on the PATH, then the usual
/// installation folders of Windows.
///
/// # Errors
///
/// Returns [`crate::ValidateError::Rscript`] if no `Rscript` executable can be found.
pub fn rscript() -> crate::ValidateResult<PathBuf> {
    if let Ok(p) = std::env::var("VARIANCE_RSCRIPT") {
        return Ok(PathBuf::from(p));
    }
    if Command::new("Rscript").arg("--version").output().is_ok_and(|o| o.status.success()) {
        return Ok(PathBuf::from("Rscript"));
    }
    let mut bases = Vec::new();
    if let Ok(l) = std::env::var("LOCALAPPDATA") {
        bases.push(Path::new(&l).join("Programs").join("R"));
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        bases.push(Path::new(&pf).join("R"));
    }
    bases.iter().find_map(|b| newest_rscript(b)).ok_or_else(|| {
        crate::ValidateError::Rscript(
            "Rscript not found: install R or set VARIANCE_RSCRIPT".to_string(),
        )
    })
}

/// Runs the reference script on a cases file.
///
/// # Errors
///
/// Returns [`crate::ValidateError::Rscript`] if `Rscript` cannot be located, fails to spawn or
/// exits with a non-zero status, or [`crate::ValidateError::Io`] if copying `reference.R` fails.
pub fn run_reference(cases: &Path, out: &Path, jobs: usize) -> crate::ValidateResult<()> {
    let rs = rscript()?;
    // The script runs from a copy next to the results: Rscript reads its file as it goes
    // (editing the script during a long campaign broke the end of a run), and the copy
    // records which script produced the results.
    let dir = out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let copy = dir.join("reference-used.R");
    std::fs::copy(script(), &copy)
        .map_err(|e| crate::ValidateError::Io(format!("{}: {e}", copy.display())))?;
    let status = Command::new(&rs)
        .arg("--vanilla")
        .arg(&copy)
        .arg(cases)
        .arg(out)
        .arg(format!("--jobs={}", jobs.max(1)))
        .status()
        .map_err(|e| crate::ValidateError::Rscript(format!("{}: {e}", rs.display())))?;
    if !status.success() {
        return Err(crate::ValidateError::Rscript(format!("reference.R failed ({status})")));
    }
    Ok(())
}
