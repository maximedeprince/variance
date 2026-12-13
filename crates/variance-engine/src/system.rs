//! Interaction with the operating system: opening a file or a link with its default
//! application, printing a file, preparing an e-mail, registering the project file
//! extension. Every function starts an external program and returns once it is started.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Quotes a string for a single-quoted PowerShell literal.
///
/// PowerShell also ends a single-quoted literal at the typographic quotes ‘ ’ ‚ ‛ (U+2018,
/// U+2019, U+201A, U+201B), so every quote character of these kinds is doubled, as
/// PowerShell's own `EscapeSingleQuotedStringContent` does. Doubling only `'` let a name such
/// as `l’essai` end the literal early: nothing opened, and the rest of the text (a sheet,
/// attachment or link from a project file) ran as a command.
#[cfg(windows)]
fn ps_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        out.push(c);
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

/// Spawns a hidden PowerShell process running `script`.
#[cfg(windows)]
fn powershell(script: &str) -> std::io::Result<()> {
    Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

/// Spawns `program` with detached standard streams and returns immediately.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn spawn(program: &str, args: &[&std::ffi::OsStr]) -> std::io::Result<()> {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

/// The error returned in the browser, where Variance cannot launch other programs.
#[cfg(target_arch = "wasm32")]
fn unsupported() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::Unsupported, "not available in the browser")
}

/// Folder of the files named by the scripts of a project that has none of its own yet: the
/// temporary folder, and in the browser the files of the user.
pub fn script_folder() -> PathBuf {
    if cfg!(target_arch = "wasm32") { PathBuf::new() } else { std::env::temp_dir() }
}

/// A folder of the system's temporary folder, for the files Variance hands to other programs.
///
/// # Errors
///
/// In the browser, which has no folders (`std::env::temp_dir` would stop the program there).
pub fn temp_folder(name: &str) -> std::io::Result<PathBuf> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        Err(unsupported())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Ok(std::env::temp_dir().join(name))
    }
}

/// Opens a file, a folder or a URL with its default application.
///
/// # Errors
///
/// Returns an I/O error if launching the platform opener fails.
pub fn open(target: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        powershell(&format!("Start-Process -FilePath {}", ps_quote(target)))
    }
    #[cfg(target_os = "macos")]
    {
        spawn("open", &[target.as_ref()])
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        spawn("xdg-open", &[target.as_ref()])
    }
    #[cfg(target_arch = "wasm32")]
    {
        open_tab(target)
    }
}

/// Opens a web page (or an e-mail link) in another tab of the browser, which opens nothing else.
#[cfg(target_arch = "wasm32")]
fn open_tab(url: &str) -> std::io::Result<()> {
    if !["https://", "http://", "mailto:"].iter().any(|scheme| url.starts_with(scheme)) {
        return Err(unsupported());
    }
    let window = js_sys::global();
    js_sys::Reflect::get(&window, &"open".into())
        .and_then(js_sys::wasm_bindgen::JsCast::dyn_into::<js_sys::Function>)
        .and_then(|open| open.call3(&window, &url.into(), &"_blank".into(), &"noopener".into()))
        .map(drop)
        .map_err(|_| unsupported())
}

/// Opens a file with its default application.
///
/// # Errors
///
/// Returns an I/O error if launching the platform opener fails.
pub fn open_path(path: &Path) -> std::io::Result<()> {
    open(&path.to_string_lossy())
}

/// Sends a file (typically a PDF) to the default printer through its default application.
///
/// # Errors
///
/// Returns an I/O error if invoking the system print command fails.
pub fn print_file(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        powershell(&format!(
            "Start-Process -FilePath {} -Verb Print",
            ps_quote(&path.to_string_lossy())
        ))
    }
    #[cfg(all(not(windows), not(target_arch = "wasm32")))]
    {
        spawn("lp", &[path.as_os_str()])
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        Err(unsupported())
    }
}

/// Opens the printer settings of the system.
///
/// # Errors
///
/// Returns an I/O error if launching the printer settings tool fails.
pub fn printer_settings() -> std::io::Result<()> {
    #[cfg(windows)]
    {
        spawn("control", &["printers".as_ref()])
    }
    #[cfg(target_os = "macos")]
    {
        spawn("open", &["x-apple.systempreferences:com.apple.preference.printfax".as_ref()])
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        spawn("system-config-printer", &[])
    }
    #[cfg(target_arch = "wasm32")]
    {
        Err(unsupported())
    }
}

/// Shows a file selected in the file manager.
///
/// # Errors
///
/// Returns an I/O error if launching the file manager fails.
pub fn reveal(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let arg = format!("/select,{}", path.display());
        spawn("explorer", &[arg.as_ref()])
    }
    #[cfg(target_os = "macos")]
    {
        spawn("open", &["-R".as_ref(), path.as_os_str()])
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let folder = path.parent().unwrap_or(path);
        spawn("xdg-open", &[folder.as_os_str()])
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        Err(unsupported())
    }
}

/// Percent-encoding of a `mailto:` field.
fn mail_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// `mailto:` link with a subject and a body.
pub fn mailto(subject: &str, body: &str) -> String {
    format!("mailto:?subject={}&body={}", mail_encode(subject), mail_encode(body))
}

/// Starts a new e-mail in the default mail program and shows `attachment` in the file
/// manager, ready to be attached (`mailto:` links cannot carry attachments).
///
/// # Errors
///
/// Returns an I/O error if opening the mail client or revealing the file fails.
pub fn mail_with_attachment(subject: &str, attachment: &Path) -> std::io::Result<()> {
    let body = format!(
        "Please find attached {}.",
        attachment.file_name().map_or_else(String::new, |n| n.to_string_lossy().to_string())
    );
    open(&mailto(subject, &body))?;
    reveal(attachment)
}

/// Associates the `.var` (projects) and `.vart` (templates) extensions with this
/// program for the current user (Windows). Elsewhere the association is made by the
/// desktop environment.
///
/// # Errors
///
/// Returns [`crate::EngineError`] if the current executable path cannot be read, if `reg`
/// fails to write a registry key, or on non-Windows platforms.
pub fn register_extension() -> crate::EngineResult<()> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()?;
        let exe = exe.display().to_string();
        let command = format!("\"{exe}\" \"%1\"");
        let icon = format!("\"{exe}\",0");
        let entries: [(&str, &str); 6] = [
            (r"HKCU\Software\Classes\.var", "Variance.Project"),
            (r"HKCU\Software\Classes\.vart", "Variance.Project"),
            (r"HKCU\Software\Classes\Variance.Project", "Variance project"),
            (r"HKCU\Software\Classes\Variance.Project\DefaultIcon", &icon),
            (r"HKCU\Software\Classes\Variance.Project\shell\open\command", &command),
            (r"HKCU\Software\Classes\Variance.Project\shell", "open"),
        ];
        for (key, value) in entries {
            let status = Command::new("reg")
                .args(["add", key, "/ve", "/d", value, "/f"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()?;
            if !status.success() {
                return Err(crate::EngineError::Other(format!(
                    "could not write the registry key {key}"
                )));
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err(crate::EngineError::Other(
            "File associations are managed by the desktop environment on this system".into(),
        ))
    }
}

/// Whether the operating system's regional format uses a comma as decimal separator.
///
/// Queried once and cached for the lifetime of the process. Inside `variance-engine`'s own unit
/// tests (`cfg!(test)`), this returns `false` so unit tests stay deterministic regardless of the
/// host locale (downstream crates running their own tests must guard if they need determinism).
#[must_use]
pub fn decimal_comma() -> bool {
    static COMMA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if cfg!(test) {
        return false;
    }
    *COMMA.get_or_init(detect_decimal_comma)
}

/// Queries the OS regional decimal separator (pure safe Rust, no console window on Windows).
#[cfg(windows)]
fn detect_decimal_comma() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Ok(out) = Command::new("reg")
        .args(["query", r"HKCU\Control Panel\International", "/v", "sDecimal"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
    else {
        return false;
    };
    out.status.success() && parse_reg_decimal(&String::from_utf8_lossy(&out.stdout))
}

/// Queries macOS regional defaults (`AppleICUNumberSymbols` / `AppleLocale`) with POSIX env fallback
/// so Finder-launched `.app` bundles detect decimal commas even when `LANG` is unset.
#[cfg(target_os = "macos")]
fn detect_decimal_comma() -> bool {
    if let Ok(out) = Command::new("defaults")
        .args(["read", "-g", "AppleICUNumberSymbols"])
        .stdin(Stdio::null())
        .output()
        && out.status.success()
        && let Some(comma) = parse_macos_icu_decimal(&String::from_utf8_lossy(&out.stdout))
    {
        return comma;
    }
    if let Ok(out) =
        Command::new("defaults").args(["read", "-g", "AppleLocale"]).stdin(Stdio::null()).output()
        && out.status.success()
    {
        let loc = String::from_utf8_lossy(&out.stdout);
        if !loc.trim().is_empty() {
            return locale_uses_decimal_comma(loc.trim());
        }
    }
    let loc = ["LC_ALL", "LC_NUMERIC", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .unwrap_or_default();
    locale_uses_decimal_comma(&loc)
}

/// Queries `LC_ALL` / `LC_NUMERIC` / `LANG` to infer whether the locale uses a decimal comma.
#[cfg(all(unix, not(target_os = "macos")))]
fn detect_decimal_comma() -> bool {
    let loc = ["LC_ALL", "LC_NUMERIC", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .unwrap_or_default();
    locale_uses_decimal_comma(&loc)
}

/// In the browser there is no system setting to read: a point by default.
#[cfg(target_arch = "wasm32")]
fn detect_decimal_comma() -> bool {
    false
}

/// Parses `defaults read -g AppleICUNumberSymbols` output for key `0` (decimal separator).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse_macos_icu_decimal(stdout: &str) -> Option<bool> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix('0') else {
            continue;
        };
        let Some(after_eq) = rest.trim().strip_prefix('=') else {
            continue;
        };
        let val = after_eq.trim().trim_end_matches(';').trim().trim_matches('"');
        if val == "," {
            return Some(true);
        }
        if val == "." {
            return Some(false);
        }
    }
    None
}

/// Whether the operating system's primary display language is French.
///
/// Queried once and cached for the lifetime of the process. Inside `variance-engine`'s own unit
/// tests (`cfg!(test)`), this returns `false` (English); downstream test suites (such as `variance`
/// UI tests) must guard on their own `cfg!(test)` when deterministic English is required.
#[must_use]
pub fn system_language_is_french() -> bool {
    static FRENCH: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if cfg!(test) {
        return false;
    }
    *FRENCH.get_or_init(detect_system_french)
}

/// Queries Windows regional `LocaleName` (pure safe Rust, no console window).
#[cfg(windows)]
fn detect_system_french() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    if let Ok(out) = Command::new("reg")
        .args(["query", r"HKCU\Control Panel\International", "/v", "LocaleName"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
        && out.status.success()
        && let Some(val) = parse_reg_sz(&String::from_utf8_lossy(&out.stdout), "LocaleName")
    {
        return locale_is_french(val);
    }
    std::env::var("LANG").is_ok_and(|loc| locale_is_french(&loc))
}

/// Queries macOS `AppleLanguages` preference with POSIX env fallback.
#[cfg(target_os = "macos")]
fn detect_system_french() -> bool {
    if let Ok(out) = Command::new("defaults")
        .args(["read", "-g", "AppleLanguages"])
        .stdin(Stdio::null())
        .output()
        && out.status.success()
        && let Some(first) = parse_macos_first_language(&String::from_utf8_lossy(&out.stdout))
    {
        return locale_is_french(first);
    }
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .is_some_and(|loc| locale_is_french(&loc))
}

/// Queries `LC_ALL` / `LC_MESSAGES` / `LANG` to detect whether the host locale is French.
#[cfg(all(unix, not(target_os = "macos")))]
fn detect_system_french() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .is_some_and(|loc| locale_is_french(&loc))
}

/// Reads the language of the browser (`navigator.language`).
#[cfg(target_arch = "wasm32")]
fn detect_system_french() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &"navigator".into())
        .and_then(|navigator| js_sys::Reflect::get(&navigator, &"language".into()))
        .ok()
        .and_then(|language| language.as_string())
        .is_some_and(|language| locale_is_french(&language))
}

/// Extracts a `REG_SZ` value named `key` from `reg query` stdout.
#[cfg_attr(not(windows), allow(dead_code))]
fn parse_reg_sz<'a>(stdout: &'a str, key: &str) -> Option<&'a str> {
    stdout.lines().find_map(|line| {
        line.contains(key).then(|| line.split("REG_SZ").nth(1).map(str::trim)).flatten()
    })
}

/// Extracts the first language tag from `defaults read -g AppleLanguages` output.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse_macos_first_language(stdout: &str) -> Option<&str> {
    for line in stdout.lines() {
        let t = line.trim().trim_end_matches(',').trim_matches('"').trim();
        if !t.is_empty() && t != "(" && t != ")" {
            return Some(t);
        }
    }
    None
}

/// Returns `true` if a BCP-47 or POSIX locale tag (such as `fr-FR`, `fr_CA.UTF-8`, or `fr`)
/// identifies French.
fn locale_is_french(locale: &str) -> bool {
    let base = locale.split(['.', '@']).next().unwrap_or("").trim();
    let lang = base.split(['_', '-']).next().unwrap_or("");
    lang.eq_ignore_ascii_case("fr")
}

/// Parses the output of `reg query "HKCU\Control Panel\International" /v sDecimal`.
#[cfg_attr(not(windows), allow(dead_code))]
fn parse_reg_decimal(stdout: &str) -> bool {
    parse_reg_sz(stdout, "sDecimal") == Some(",")
}

/// Infers whether a POSIX locale identifier (such as `fr_FR.UTF-8` or `de_CH.UTF-8`) uses a
/// decimal comma.
#[cfg_attr(any(windows, target_arch = "wasm32"), allow(dead_code))]
fn locale_uses_decimal_comma(locale: &str) -> bool {
    let base = locale.split(['.', '@']).next().unwrap_or("").trim();
    if base.is_empty() || base.eq_ignore_ascii_case("C") || base.eq_ignore_ascii_case("POSIX") {
        return false;
    }
    let mut parts = base.split(['_', '-']);
    let lang = parts.next().unwrap_or("").to_ascii_lowercase();
    let region = parts.next().unwrap_or("").to_ascii_uppercase();
    if matches!(
        region.as_str(),
        "CH" | "MX" | "US" | "GT" | "HN" | "NI" | "PA" | "PR" | "SV" | "DO"
    ) {
        return false;
    }
    matches!(
        lang.as_str(),
        "af" | "bg"
            | "ca"
            | "cs"
            | "da"
            | "de"
            | "el"
            | "es"
            | "et"
            | "eu"
            | "fi"
            | "fr"
            | "gl"
            | "hr"
            | "hu"
            | "id"
            | "is"
            | "it"
            | "lt"
            | "lv"
            | "nb"
            | "nl"
            | "nn"
            | "no"
            | "pl"
            | "pt"
            | "ro"
            | "ru"
            | "sk"
            | "sl"
            | "sr"
            | "sv"
            | "tr"
            | "uk"
            | "vi"
    )
}

/// One row of the comparison table produced by a Variance R verification script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RComparisonRow {
    /// Name of the statistical quantity compared.
    pub quantity: String,
    /// Value shown by Variance.
    pub variance: String,
    /// Value computed by R.
    pub r: String,
    /// Whether R and Variance agree within tolerance.
    pub agree: bool,
}

/// Result of running a Variance R verification script with `Rscript`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RCheckRun {
    /// Path to the `Rscript` executable that ran the check.
    pub rscript: PathBuf,
    /// Path to the `.R` script executed.
    pub script_path: PathBuf,
    /// Path to the companion `.csv` data file.
    pub data_path: PathBuf,
    /// Whether `Rscript` exited with a zero status code.
    pub success: bool,
    /// Process exit code, when available.
    pub exit_code: Option<i32>,
    /// Captured standard output (UTF-8).
    pub stdout: String,
    /// Captured standard error (UTF-8).
    pub stderr: String,
    /// Structured comparison rows extracted from R's `comparison` data frame.
    pub rows: Vec<RComparisonRow>,
    /// Missing R package name extracted from `stderr`, if R failed due to a missing package.
    pub missing_package: Option<String>,
}

impl RCheckRun {
    /// Whether R succeeded, compared at least one quantity, and agreed with Variance on every row.
    #[must_use]
    pub fn all_agree(&self) -> bool {
        self.success && !self.rows.is_empty() && self.rows.iter().all(|row| row.agree)
    }

    /// Number of compared quantities where R and Variance differed.
    #[must_use]
    pub fn disagreement_count(&self) -> usize {
        self.rows.iter().filter(|row| !row.agree).count()
    }

    /// Formats the structured comparison table as tab-separated values suitable for pasting into
    /// a spreadsheet or document.
    #[must_use]
    pub fn format_tsv(&self) -> String {
        let mut out = String::from("Quantity\tVariance\tR\tAgreement\n");
        for row in &self.rows {
            let status = if row.agree { "yes" } else { "NO" };
            out.push_str(&format!("{}\t{}\t{}\t{status}\n", row.quantity, row.variance, row.r));
        }
        out
    }
}

/// Applies the Windows `CREATE_NO_WINDOW` flag so background probes and `Rscript` runs never
/// flash a console window over the desktop interface.
#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

/// No-op on non-Windows platforms.
#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

/// Extracts numeric version components from an installation folder name such as `R-4.6.2`.
#[cfg_attr(not(windows), allow(dead_code))]
fn r_version_key(name: &str) -> Vec<u32> {
    name.trim_start_matches("R-")
        .split(['.', '-', '_'])
        .filter_map(|part| part.parse::<u32>().ok())
        .collect()
}

/// Finds the newest `R-*/bin/Rscript.exe` (or `bin/x64/Rscript.exe`) under a Windows folder.
#[cfg(windows)]
fn newest_windows_rscript(base: &Path) -> Option<PathBuf> {
    let mut dirs: Vec<(Vec<u32>, String, PathBuf)> = std::fs::read_dir(base)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter_map(|p| {
            let name = p.file_name()?.to_string_lossy().to_string();
            name.starts_with("R-").then(|| (r_version_key(&name), name, p))
        })
        .collect();
    dirs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    dirs.into_iter().rev().find_map(|(_, _, d)| {
        let direct = d.join("bin").join("Rscript.exe");
        if direct.exists() {
            return Some(direct);
        }
        let x64 = d.join("bin").join("x64").join("Rscript.exe");
        x64.exists().then_some(x64)
    })
}

/// Checks whether a candidate `Rscript` executable runs cleanly with `--version`.
fn probe_rscript(program: &Path) -> bool {
    let mut cmd = Command::new(program);
    cmd.arg("--version").stdin(Stdio::null());
    hide_console(&mut cmd);
    cmd.output().is_ok_and(|o| o.status.success())
}

/// Locates an `Rscript` executable on the user's machine.
///
/// Search order:
/// 1. The `VARIANCE_RSCRIPT` environment variable (if set and non-empty).
/// 2. `Rscript` on the system `PATH`.
/// 3. Standard platform installation folders (`%LOCALAPPDATA%\Programs\R` and
///    `%ProgramFiles%\R` on Windows; Homebrew and `R.framework` on macOS; `/usr/bin` and
///    `/usr/local/bin` on Linux).
#[must_use]
pub fn find_rscript() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("VARIANCE_RSCRIPT") {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed);
            if candidate.exists() || probe_rscript(&candidate) {
                return Some(candidate);
            }
        }
    }
    if probe_rscript(Path::new("Rscript")) {
        return Some(PathBuf::from("Rscript"));
    }
    #[cfg(windows)]
    {
        let mut bases = Vec::new();
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            bases.push(PathBuf::from(local).join("Programs").join("R"));
        }
        if let Ok(pf) = std::env::var("ProgramFiles") {
            bases.push(PathBuf::from(pf).join("R"));
        }
        if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
            bases.push(PathBuf::from(pf86).join("R"));
        }
        bases.iter().find_map(|b| newest_windows_rscript(b))
    }
    #[cfg(target_os = "macos")]
    {
        [
            "/opt/homebrew/bin/Rscript",
            "/usr/local/bin/Rscript",
            "/Library/Frameworks/R.framework/Resources/bin/Rscript",
        ]
        .iter()
        .map(PathBuf::from)
        .find(|p| p.exists())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        ["/usr/bin/Rscript", "/usr/local/bin/Rscript"]
            .iter()
            .map(PathBuf::from)
            .find(|p| p.exists())
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// Short human-readable label for a detected `Rscript` path (for example `"R-4.6.2"`).
#[must_use]
pub fn rscript_label(path: &Path) -> String {
    let text = path.to_string_lossy();
    let parts: Vec<&str> = text.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    for s in &parts {
        if s.starts_with("R-") {
            return (*s).to_string();
        }
    }
    if let Some(i) = parts.iter().position(|&s| s == "Versions")
        && let Some(ver) = parts.get(i + 1)
        && ver.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        return format!("R-{}", ver.split('-').next().unwrap_or(ver));
    }
    parts.last().map_or_else(|| "Rscript".to_string(), |n| (*n).to_string())
}

/// Small R driver evaluated by [`run_r_script`] to run a Variance script in a clean environment
/// and export its `comparison` table as UTF-8 TSV alongside normal console output.
const R_CHECK_DRIVER: &str = concat!(
    "a <- commandArgs(trailingOnly = TRUE); ",
    "env <- new.env(parent = globalenv()); ",
    "source(a[1], local = env, encoding = \"UTF-8\"); ",
    "cmp <- env$comparison; ",
    "if (!is.null(cmp) && is.data.frame(cmp) && nrow(cmp) > 0 && ncol(cmp) >= 4) { ",
    "  lines <- paste(cmp[[1]], cmp[[2]], cmp[[3]], cmp[[4]], sep = \"\\t\"); ",
    "  con <- file(a[2], open = \"wb\"); ",
    "  writeBin(charToRaw(enc2utf8(paste0(paste(lines, collapse = \"\\n\"), \"\\n\"))), con); ",
    "  close(con); ",
    "}",
);

/// Parses the 4-column UTF-8 TSV written by [`R_CHECK_DRIVER`].
fn parse_comparison_tsv(tsv: &str) -> Vec<RComparisonRow> {
    tsv.lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let mut cols = line.split('\t');
            let quantity = cols.next()?.trim().to_string();
            let variance = cols.next()?.trim().to_string();
            let r = cols.next()?.trim().to_string();
            let agree_str = cols.next()?.trim();
            let agree =
                agree_str.eq_ignore_ascii_case("yes") || agree_str.eq_ignore_ascii_case("oui");
            Some(RComparisonRow { quantity, variance, r, agree })
        })
        .collect()
}

/// Extracts the package name from an R error message such as
/// `Error in library(lme4) : there is no package called 'lme4'`.
fn extract_missing_package(stderr: &str) -> Option<String> {
    let marker = "there is no package called ";
    let idx = stderr.find(marker)?;
    let rest = &stderr[idx + marker.len()..];
    let first = rest.chars().next()?;
    let after = &rest[first.len_utf8()..];
    let end = after.find(['\'', '"', '\u{2019}', '\u{201d}', '\r', '\n'])?;
    let pkg = after[..end].trim();
    (!pkg.is_empty()).then(|| pkg.to_string())
}

/// Runs a Variance R verification script through `rscript`, capturing both console output and
/// the structured comparison table (`comparison` data frame).
///
/// # Errors
///
/// Returns an I/O error if spawning `rscript` fails.
pub fn run_r_script(
    rscript: &Path,
    script_path: &Path,
    data_path: &Path,
) -> std::io::Result<RCheckRun> {
    let parent = script_path.parent().unwrap_or_else(|| Path::new("."));
    let tsv_path = parent.join("variance-comparison.tsv");
    let _ = std::fs::remove_file(&tsv_path);

    let mut cmd = Command::new(rscript);
    // On Windows, POSIX shells may supply C.UTF-8. R's Windows runtime rejects that
    // spelling and falls back to ASCII, so source() cannot open non-ASCII project names.
    // Use the Windows UTF-8 spelling only for those aliases, in this child process.
    #[cfg(windows)]
    for key in ["LC_ALL", "LC_CTYPE", "LC_COLLATE", "LC_MONETARY", "LC_TIME", "LANG"] {
        if std::env::var(key).is_ok_and(|value| {
            value.eq_ignore_ascii_case("C.UTF-8") || value.eq_ignore_ascii_case("C.utf8")
        }) {
            cmd.env(key, ".UTF-8");
        }
    }
    cmd.args(["--no-init-file", "--no-restore", "-e", R_CHECK_DRIVER])
        .arg(script_path)
        .arg(&tsv_path)
        .current_dir(parent)
        .stdin(Stdio::null());
    hide_console(&mut cmd);

    let output = cmd.output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let rows =
        std::fs::read_to_string(&tsv_path).map(|s| parse_comparison_tsv(&s)).unwrap_or_default();
    let _ = std::fs::remove_file(&tsv_path);
    let missing_package = extract_missing_package(&stderr);

    Ok(RCheckRun {
        rscript: rscript.to_path_buf(),
        script_path: script_path.to_path_buf(),
        data_path: data_path.to_path_buf(),
        success: output.status.success(),
        exit_code: output.status.code(),
        stdout,
        stderr,
        rows,
        missing_package,
    })
}

/// Result of running a Variance Python verification script (`python` / `python3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyCheckRun {
    /// Path to the Python interpreter that ran the check.
    pub python: PathBuf,
    /// Path to the `.py` script executed.
    pub script_path: PathBuf,
    /// Path to the companion `.csv` data file.
    pub data_path: PathBuf,
    /// Whether Python exited with a zero status code.
    pub success: bool,
    /// Process exit code, when available.
    pub exit_code: Option<i32>,
    /// Captured standard output (UTF-8).
    pub stdout: String,
    /// Captured standard error (UTF-8).
    pub stderr: String,
    /// Structured comparison rows emitted via `VARIANCE_COMPARISON_TSV`.
    pub rows: Vec<RComparisonRow>,
    /// Missing Python module extracted from `ModuleNotFoundError` in `stderr`, if any.
    pub missing_package: Option<String>,
}

impl PyCheckRun {
    /// Whether Python succeeded, compared at least one quantity, and agreed with Variance on every row.
    #[must_use]
    pub fn all_agree(&self) -> bool {
        self.success && !self.rows.is_empty() && self.rows.iter().all(|row| row.agree)
    }

    /// Number of compared quantities where Python and Variance differed.
    #[must_use]
    pub fn disagreement_count(&self) -> usize {
        self.rows.iter().filter(|row| !row.agree).count()
    }

    /// Formats the structured comparison table as tab-separated values.
    #[must_use]
    pub fn format_tsv(&self) -> String {
        let mut out = String::from("Quantity\tVariance\tPython\tAgreement\n");
        for row in &self.rows {
            let status = if row.agree { "yes" } else { "NO" };
            out.push_str(&format!("{}\t{}\t{}\t{status}\n", row.quantity, row.variance, row.r));
        }
        out
    }
}

/// Checks whether a candidate Python interpreter runs cleanly and reports Python 3.
fn probe_python(program: &Path) -> bool {
    let mut cmd = Command::new(program);
    cmd.arg("--version").stdin(Stdio::null());
    hide_console(&mut cmd);
    cmd.output().is_ok_and(|o| {
        o.status.success() && {
            let ver = format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
            ver.contains("Python 3.")
        }
    })
}

/// Locates a Python 3 interpreter on the user's machine.
///
/// Search order:
/// 1. `VARIANCE_PYTHON` environment variable.
/// 2. `python3` / `python` on `PATH`.
/// 3. Standard platform locations (`%LOCALAPPDATA%\Programs\Python` on Windows; Homebrew and
///    `/usr/bin/python3` on macOS/Linux).
#[must_use]
pub fn find_python() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("VARIANCE_PYTHON") {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            let candidate = PathBuf::from(trimmed);
            if candidate.exists() || probe_python(&candidate) {
                return Some(candidate);
            }
        }
    }
    for name in if cfg!(windows) { ["python", "python3"] } else { ["python3", "python"] } {
        let p = PathBuf::from(name);
        if probe_python(&p) {
            return Some(p);
        }
    }
    #[cfg(target_os = "macos")]
    {
        ["/opt/homebrew/bin/python3", "/usr/local/bin/python3", "/usr/bin/python3"]
            .iter()
            .map(PathBuf::from)
            .find(|p| p.exists())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        ["/usr/bin/python3", "/usr/local/bin/python3"]
            .iter()
            .map(PathBuf::from)
            .find(|p| p.exists())
    }
    #[cfg(windows)]
    {
        let local = std::env::var("LOCALAPPDATA").ok()?;
        let base = PathBuf::from(local).join("Programs").join("Python");
        std::fs::read_dir(base).ok()?.filter_map(|e| e.ok().map(|e| e.path())).find_map(|dir| {
            let exe = dir.join("python.exe");
            exe.exists().then_some(exe)
        })
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// Short human-readable label for a detected Python interpreter (for example `"Python 3.11.0"`).
#[must_use]
pub fn python_label(path: &Path) -> String {
    let mut cmd = Command::new(path);
    cmd.arg("--version").stdin(Stdio::null());
    hide_console(&mut cmd);
    if let Ok(out) = cmd.output()
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    path.file_name().map_or_else(|| "python3".into(), |n| n.to_string_lossy().into_owned())
}

/// Extracts the missing package name from `ModuleNotFoundError: No module named 'scipy'`.
fn extract_missing_python_package(stderr: &str) -> Option<String> {
    let marker = "No module named ";
    let idx = stderr.find(marker)?;
    let rest = &stderr[idx + marker.len()..];
    let first = rest.chars().next()?;
    let after = &rest[first.len_utf8()..];
    let end = after.find(['\'', '"', '\r', '\n'])?;
    let pkg = after[..end].split('.').next()?.trim();
    (!pkg.is_empty()).then(|| pkg.to_string())
}

/// Runs a Variance Python verification script through `python`, capturing stdout, stderr, and the
/// structured comparison TSV.
///
/// # Errors
///
/// Returns an I/O error if spawning `python` fails.
pub fn run_python_script(
    python: &Path,
    script_path: &Path,
    data_path: &Path,
) -> std::io::Result<PyCheckRun> {
    let parent = script_path.parent().unwrap_or_else(|| Path::new("."));
    let tsv_path = parent.join("variance-py-comparison.tsv");
    let _ = std::fs::remove_file(&tsv_path);

    let mut cmd = Command::new(python);
    cmd.arg(script_path)
        .current_dir(parent)
        .env("PYTHONIOENCODING", "utf-8")
        .env("VARIANCE_COMPARISON_TSV", &tsv_path)
        .stdin(Stdio::null());
    hide_console(&mut cmd);

    let output = cmd.output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let rows =
        std::fs::read_to_string(&tsv_path).map(|s| parse_comparison_tsv(&s)).unwrap_or_default();
    let _ = std::fs::remove_file(&tsv_path);
    let missing_package = extract_missing_python_package(&stderr);

    Ok(PyCheckRun {
        python: python.to_path_buf(),
        script_path: script_path.to_path_buf(),
        data_path: data_path.to_path_buf(),
        success: output.status.success(),
        exit_code: output.status.code(),
        stdout,
        stderr,
        rows,
        missing_package,
    })
}

/// Embedded PowerShell/C# helper that places vector `CF_ENHMETAFILE`, lossless `"PNG"`, and
/// `CF_DIB` onto the Windows clipboard in a single atomic `OpenClipboard` transaction.
#[cfg(windows)]
const WIN_VECTOR_CLIP_SCRIPT: &str = r#"
param([string]$EmfPath, [string]$PngPath)
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

public static class VarianceClipboard {
    const uint CF_DIB = 8;
    const uint CF_ENHMETAFILE = 14;
    const uint GMEM_MOVEABLE = 0x0002;

    [DllImport("user32.dll", SetLastError = true)] static extern bool OpenClipboard(IntPtr hWnd);
    [DllImport("user32.dll", SetLastError = true)] static extern bool EmptyClipboard();
    [DllImport("user32.dll", SetLastError = true)] static extern bool CloseClipboard();
    [DllImport("user32.dll", SetLastError = true)] static extern IntPtr SetClipboardData(uint fmt, IntPtr hMem);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern uint RegisterClipboardFormatW(string name);
    [DllImport("gdi32.dll", SetLastError = true)] static extern IntPtr SetEnhMetaFileBits(uint cb, byte[] data);
    [DllImport("gdi32.dll")] static extern bool DeleteEnhMetaFile(IntPtr hemf);
    [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr GlobalAlloc(uint flags, UIntPtr bytes);
    [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr GlobalLock(IntPtr hMem);
    [DllImport("kernel32.dll")] static extern bool GlobalUnlock(IntPtr hMem);
    [DllImport("kernel32.dll")] static extern IntPtr GlobalFree(IntPtr hMem);

    static bool SetBytes(uint fmt, byte[] data) {
        IntPtr h = GlobalAlloc(GMEM_MOVEABLE, (UIntPtr)data.Length);
        if (h == IntPtr.Zero) return false;
        IntPtr p = GlobalLock(h);
        if (p == IntPtr.Zero) { GlobalFree(h); return false; }
        Marshal.Copy(data, 0, p, data.Length);
        GlobalUnlock(h);
        if (SetClipboardData(fmt, h) == IntPtr.Zero) { GlobalFree(h); return false; }
        return true;
    }

    static byte[] PngToDib(byte[] png) {
        using (var ms = new MemoryStream(png))
        using (var src = new Bitmap(ms))
        using (var bmp = new Bitmap(src.Width, src.Height, PixelFormat.Format32bppArgb)) {
            using (var g = Graphics.FromImage(bmp)) {
                g.Clear(Color.White);
                g.DrawImage(src, 0, 0, src.Width, src.Height);
            }
            int w = bmp.Width, h = bmp.Height, stride = w * 4;
            var dib = new byte[40 + stride * h];
            Buffer.BlockCopy(BitConverter.GetBytes(40), 0, dib, 0, 4);
            Buffer.BlockCopy(BitConverter.GetBytes(w), 0, dib, 4, 4);
            Buffer.BlockCopy(BitConverter.GetBytes(h), 0, dib, 8, 4);
            Buffer.BlockCopy(BitConverter.GetBytes((short)1), 0, dib, 12, 2);
            Buffer.BlockCopy(BitConverter.GetBytes((short)32), 0, dib, 14, 2);
            Buffer.BlockCopy(BitConverter.GetBytes(stride * h), 0, dib, 20, 4);
            var bd = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            try {
                for (int y = 0; y < h; y++) {
                    IntPtr row = IntPtr.Add(bd.Scan0, (h - 1 - y) * bd.Stride);
                    Marshal.Copy(row, dib, 40 + y * stride, stride);
                }
            } finally {
                bmp.UnlockBits(bd);
            }
            return dib;
        }
    }

    public static void SetVectorAndPng(string emfPath, string pngPath) {
        byte[] emf = File.ReadAllBytes(emfPath);
        byte[] png = File.ReadAllBytes(pngPath);
        byte[] dib = PngToDib(png);
        bool opened = false;
        for (int i = 0; i < 6 && !opened; i++) {
            opened = OpenClipboard(IntPtr.Zero);
            if (!opened) Thread.Sleep(25);
        }
        if (!opened) throw new InvalidOperationException("OpenClipboard failed");
        try {
            EmptyClipboard();
            IntPtr hemf = SetEnhMetaFileBits((uint)emf.Length, emf);
            if (hemf == IntPtr.Zero) throw new InvalidOperationException("SetEnhMetaFileBits failed");
            if (SetClipboardData(CF_ENHMETAFILE, hemf) == IntPtr.Zero) {
                DeleteEnhMetaFile(hemf);
                throw new InvalidOperationException("SetClipboardData(EMF) failed");
            }
            uint cfPng = RegisterClipboardFormatW("PNG");
            if (cfPng != 0) SetBytes(cfPng, png);
            SetBytes(CF_DIB, dib);
        } finally {
            CloseClipboard();
        }
    }
}
"@
[VarianceClipboard]::SetVectorAndPng($EmfPath, $PngPath)
"#;

/// Places a vector EMF alongside a lossless PNG and DIB bitmap on the system clipboard.
///
/// On Windows this writes `CF_ENHMETAFILE` (preferred by Word, PowerPoint, and vector editors),
/// `"PNG"`, and `CF_DIB` in a single atomic clipboard update without using `unsafe` Rust.
/// Returns `Ok(true)` when the vector clipboard payload was installed, or `Ok(false)` on
/// platforms that only support raster clipboard copy via `arboard`.
///
/// # Errors
///
/// Returns an I/O error if writing temporary staging files or running the platform clipboard
/// helper fails.
pub fn copy_vector_image(emf: &[u8], png: &[u8]) -> std::io::Result<bool> {
    if cfg!(test) {
        return Ok(false);
    }
    #[cfg(windows)]
    {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let dir = std::env::temp_dir().join("variance-clipboard");
        std::fs::create_dir_all(&dir)?;
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let emf_path = dir.join(format!("clip-{pid}-{n}.emf"));
        let png_path = dir.join(format!("clip-{pid}-{n}.png"));
        let ps1_path = dir.join(format!("clip-{pid}-{n}.ps1"));
        std::fs::write(&emf_path, emf)?;
        std::fs::write(&png_path, png)?;
        std::fs::write(&ps1_path, WIN_VECTOR_CLIP_SCRIPT)?;
        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-STA",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&ps1_path)
        .arg(&emf_path)
        .arg(&png_path)
        .stdin(Stdio::null());
        hide_console(&mut cmd);
        let out = cmd.output();
        let _ = std::fs::remove_file(&emf_path);
        let _ = std::fs::remove_file(&png_path);
        let _ = std::fs::remove_file(&ps1_path);
        let out = out?;
        if out.status.success() {
            Ok(true)
        } else {
            Err(std::io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_string()))
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (emf, png);
        Ok(false)
    }
}

/// Metadata for the latest GitHub release returned by [`check_latest_github_release`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    /// Git tag name (for example `"v0.3.0"`).
    pub tag: String,
    /// Normalized semantic version without a leading `v` (for example `"0.3.0"`).
    pub version: String,
    /// Public web URL to the GitHub release page.
    pub url: String,
    /// Optional release notes body (first ~1,500 chars for preview).
    pub notes: String,
}

/// Returns `true` when `latest` is strictly newer than `current` under `SemVer` 2.0.0 precedence
/// (ignoring a leading `v` and any `+build` metadata; a stable release ranks above any pre-release
/// of the same `major.minor.patch`).
#[must_use]
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    compare_semver(latest, current) == std::cmp::Ordering::Greater
}

/// Compares two `SemVer` 2.0.0 version strings (`major.minor.patch[-pre][+build]`).
fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (ca, pa) = parse_semver(a);
    let (cb, pb) = parse_semver(b);
    ca.cmp(&cb).then_with(|| match (pa, pb) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(sa), Some(sb)) => compare_prerelease(sa, sb),
    })
}

/// Splits `"v0.3.0-rc.1+build"` into `((0, 3, 0), Some("rc.1"))`.
fn parse_semver(version: &str) -> ((u32, u32, u32), Option<&str>) {
    let clean = version.trim().trim_start_matches(['v', 'V']);
    let without_build = clean.split('+').next().unwrap_or("");
    let (core, pre) = match without_build.split_once('-') {
        Some((c, p)) if !p.is_empty() => (c, Some(p)),
        Some((c, _)) => (c, None),
        None => (without_build, None),
    };
    let mut parts = core.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let tuple = (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0));
    (tuple, pre)
}

/// Compares two dot-separated `SemVer` pre-release identifiers per `SemVer` 2.0.0 §11.4.
fn compare_prerelease(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let mut ia = a.split('.');
    let mut ib = b.split('.');
    loop {
        match (ia.next(), ib.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(xa), Some(xb)) => {
                let ord = match (xa.parse::<u64>(), xb.parse::<u64>()) {
                    (Ok(na), Ok(nb)) => na.cmp(&nb),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => xa.cmp(xb),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// Parses the JSON payload of `GET /repos/{owner}/{repo}/releases/latest`.
fn parse_github_release_json(body: &str, repo: &str) -> Result<ReleaseInfo, String> {
    let val: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("Invalid response from GitHub: {e}"))?;
    let tag = val
        .get("tag_name")
        .and_then(serde_json::Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "GitHub release response did not include a tag name.".to_string())?
        .trim()
        .to_string();
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    let url = val
        .get("html_url")
        .and_then(serde_json::Value::as_str)
        .filter(|s| s.starts_with("https://"))
        .map_or_else(
            || format!("https://github.com/{repo}/releases/tag/{tag}"),
            ToString::to_string,
        );
    let raw_notes = val.get("body").and_then(serde_json::Value::as_str).unwrap_or("").trim();
    let notes = raw_notes.chars().take(1_500).collect();
    Ok(ReleaseInfo { tag, version, url, notes })
}

/// Queries the public GitHub Releases API for the latest published version of `repo`
/// (for example `"maximedeprince/variance"`).
///
/// Strictly opt-in: Variance never calls this automatically on startup.
///
/// # Errors
///
/// Returns a concise human-readable message if `curl` is unavailable, the network is unreachable,
/// or GitHub returns a non-success response.
pub fn check_latest_github_release(repo: &str) -> Result<ReleaseInfo, String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args([
        "-fsSL",
        "--max-time",
        "8",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: Variance",
        &url,
    ])
    .stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| format!("Could not contact GitHub ({e})."))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let msg = err.trim();
        return Err(if msg.is_empty() {
            "Could not reach GitHub Releases (offline or rate-limited).".into()
        } else {
            format!("Could not reach GitHub Releases ({msg}).")
        });
    }
    parse_github_release_json(&String::from_utf8_lossy(&out.stdout), repo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_links_are_encoded() {
        assert_eq!(mailto("Graph 1", "a&b"), "mailto:?subject=Graph%201&body=a%26b");
    }

    /// PowerShell reads the quoted text back unchanged: typographic quotes stay inside the
    /// literal, and what follows them is not run as a command.
    #[cfg(windows)]
    #[test]
    fn powershell_literals_keep_typographic_quotes() {
        assert_eq!(ps_quote("l'essai"), "'l''essai'");
        assert_eq!(ps_quote("l\u{2019}essai"), "'l\u{2019}\u{2019}essai'");
        let text = "C:\\Temp\\l\u{2019};Write-Output INJECTED;\u{2018}\u{201A}\u{201B}' $x `n";
        let script = format!(
            "[Console]::OutputEncoding = [Text.Encoding]::UTF8; Write-Output {}",
            ps_quote(text)
        );
        let out = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .stdin(Stdio::null())
            .output()
            .expect("PowerShell runs");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim_end(), text);
    }

    #[test]
    fn reg_decimal_parser_handles_comma_and_point() {
        let fr = "\r\nHKEY_CURRENT_USER\\Control Panel\\International\r\n    sDecimal    REG_SZ    ,\r\n";
        let us = "\r\nHKEY_CURRENT_USER\\Control Panel\\International\r\n    sDecimal    REG_SZ    .\r\n";
        assert!(parse_reg_decimal(fr));
        assert!(!parse_reg_decimal(us));
        assert!(!parse_reg_decimal(""));
    }

    #[test]
    fn posix_locale_decimal_detection() {
        assert!(locale_uses_decimal_comma("fr_FR.UTF-8"));
        assert!(locale_uses_decimal_comma("de_DE@euro"));
        assert!(!locale_uses_decimal_comma("en_US.UTF-8"));
        assert!(!locale_uses_decimal_comma("fr_CH.UTF-8"));
        assert!(!locale_uses_decimal_comma("es_MX.UTF-8"));
        assert!(!locale_uses_decimal_comma("C"));
    }

    #[test]
    fn r_version_sorting_handles_multi_digit_minor_versions() {
        assert!(r_version_key("R-4.10.0") > r_version_key("R-4.6.2"));
        assert!(r_version_key("R-4.6.2") > r_version_key("R-4.6.1"));
        assert_eq!(
            rscript_label(Path::new(
                r"C:\Users\me\AppData\Local\Programs\R\R-4.6.2\bin\Rscript.exe"
            )),
            "R-4.6.2"
        );
        assert_eq!(
            rscript_label(Path::new(
                "/Library/Frameworks/R.framework/Versions/4.5-arm64/Resources/bin/Rscript"
            )),
            "R-4.5"
        );
    }

    #[test]
    fn locale_and_macos_parsers_work_cross_platform() {
        assert!(locale_is_french("fr-FR"));
        assert!(locale_is_french("fr_CA.UTF-8"));
        assert!(locale_is_french("fr"));
        assert!(!locale_is_french("en-US"));
        assert!(!locale_is_french("de_DE.UTF-8"));

        let icu_fr = "{\n    0 = \",\";\n    1 = \"\\U202f\";\n}\n";
        let icu_us = "{\n    0 = \".\";\n    1 = \",\";\n}\n";
        assert_eq!(parse_macos_icu_decimal(icu_fr), Some(true));
        assert_eq!(parse_macos_icu_decimal(icu_us), Some(false));

        let langs = "(\n    \"fr-FR\",\n    \"en-US\"\n)\n";
        assert_eq!(parse_macos_first_language(langs), Some("fr-FR"));
        assert_eq!(
            parse_reg_sz("    LocaleName    REG_SZ    fr-FR\r\n", "LocaleName"),
            Some("fr-FR")
        );
    }

    #[test]
    fn comparison_tsv_and_missing_package_parsers() {
        let tsv = "F\t92.12422\t92.12422\tyes\nP value\t0.001\t0.002\tNON\nR²\t0.89\t0.89\toui\n";
        let rows = parse_comparison_tsv(tsv);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].agree);
        assert!(!rows[1].agree);
        assert!(rows[2].agree);
        assert_eq!(rows[0].quantity, "F");

        assert_eq!(
            extract_missing_package("Error in library(lme4) : there is no package called 'lme4'\n"),
            Some("lme4".into())
        );
        assert_eq!(
            extract_missing_package("Error: there is no package called \u{2018}survival\u{2019}\n"),
            Some("survival".into())
        );
        assert_eq!(extract_missing_package("other error"), None);
        assert_eq!(
            extract_missing_python_package(
                "Traceback (most recent call last):\nModuleNotFoundError: No module named 'scipy.stats'\n"
            ),
            Some("scipy".into())
        );
    }

    #[test]
    fn semver_and_github_release_parser() {
        assert!(is_newer_version("0.2.0", "v0.3.0"));
        assert!(is_newer_version("0.2.9", "0.10.0"));
        assert!(!is_newer_version("0.3.0", "v0.3.0"));
        assert!(!is_newer_version("0.3.0", "v0.2.9"));
        // Pre-release SemVer 2.0.0 precedence.
        assert!(is_newer_version("0.3.0-rc.1", "v0.3.0"));
        assert!(!is_newer_version("0.3.0", "v0.3.0-rc.1"));
        assert!(is_newer_version("0.3.0-rc.1", "0.3.0-rc.2"));
        assert!(is_newer_version("0.3.0-rc.2", "0.3.0-rc.10"));
        assert!(is_newer_version("0.3.0-alpha", "0.3.0-beta"));
        assert!(is_newer_version("0.3.0-alpha", "0.3.0-alpha.1"));
        assert!(!is_newer_version("0.3.0-rc.2", "0.3.0-rc.2+build.1"));

        let json = r#"{"tag_name":"v0.3.0","html_url":"https://github.com/maximedeprince/variance/releases/tag/v0.3.0","body":"Highlights"}"#;
        let info = parse_github_release_json(json, "maximedeprince/variance").unwrap();
        assert_eq!(info.tag, "v0.3.0");
        assert_eq!(info.version, "0.3.0");
        assert_eq!(info.notes, "Highlights");
    }
}
