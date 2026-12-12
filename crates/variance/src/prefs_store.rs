//! Persistence of preferences and auto-saved files in the user's configuration folder.

use std::path::PathBuf;
use variance_engine::core::prefs::Preferences;

/// Configuration folder (`%APPDATA%\Variance` on Windows, `~/Library/Application Support/Variance`
/// on macOS, `~/.config/Variance` on Linux). Tests use a temporary folder, so that they never
/// touch the preferences of the user.
pub fn config_dir() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join("variance-tests");
    }
    // The browser has no folders: reading and writing there fail quietly, and the preferences
    // are the defaults.
    if cfg!(target_arch = "wasm32") {
        return PathBuf::from("Variance");
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let xdg = home.join(".config").join("Variance");
            if xdg.exists() {
                return xdg;
            }
            return home.join("Library").join("Application Support").join("Variance");
        }
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("Variance")
}

/// Folder of automatic backups.
pub fn autosave_dir() -> PathBuf {
    config_dir().join("autosave")
}

/// Loads the preferences (defaults when missing or invalid).
pub fn load() -> Preferences {
    let sys_fr = !cfg!(test) && variance_engine::system::system_language_is_french();
    let Ok(raw) = std::fs::read_to_string(config_dir().join("preferences.json")) else {
        let mut prefs = Preferences::default();
        prefs.guide_english = !prefs.is_french(sys_fr);
        return prefs;
    };
    let mut prefs: Preferences = serde_json::from_str(&raw).unwrap_or_default();
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
        // Migrate legacy boolean preference: an explicit `true` keeps Comma, while the old
        // untouched `false` default becomes `System` (automatic).
        if v.get("decimal_separator").is_none()
            && v.get("decimal_comma").and_then(serde_json::Value::as_bool) == Some(true)
        {
            prefs.decimal_separator = variance_engine::core::prefs::DecimalSeparator::Comma;
        }
        // Align the initial guide language with the active UI language if never saved explicitly.
        if v.get("guide_english").is_none() {
            prefs.guide_english = !prefs.is_french(sys_fr);
        }
    }
    prefs
}

/// Saves the preferences (errors are ignored: preferences are a convenience).
pub fn save(prefs: &Preferences) {
    let dir = config_dir();
    if std::fs::create_dir_all(&dir).is_ok()
        && let Ok(s) = serde_json::to_string_pretty(prefs)
    {
        let _ = std::fs::write(dir.join("preferences.json"), s);
    }
}

/// Import choices saved with "Save these settings as the default" (defaults when missing).
pub fn load_import_defaults() -> variance_engine::io::import::ImportOptions {
    std::fs::read_to_string(config_dir().join("import_defaults.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Saves the import choices as the default (without what belongs to one import: table
/// name, worksheet, destination info sheet).
pub fn save_import_defaults(opts: &variance_engine::io::import::ImportOptions) {
    let mut o = opts.clone();
    o.table_name = None;
    o.sheet = None;
    o.info_sheet = None;
    let dir = config_dir();
    if std::fs::create_dir_all(&dir).is_ok()
        && let Ok(s) = serde_json::to_string_pretty(&o)
    {
        let _ = std::fs::write(dir.join("import_defaults.json"), s);
    }
}

/// Appends a line to the diagnostic log (Preferences › Extended log).
pub fn log(line: &str) {
    use std::io::Write;
    let dir = config_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let secs =
        web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Ok(mut f) =
        std::fs::OpenOptions::new().create(true).append(true).open(dir.join("variance.log"))
    {
        let _ = writeln!(f, "{secs}	{line}");
    }
}
