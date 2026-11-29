//! Build script: on Windows, gives the executable its icon (`assets/variance.ico`) and its
//! version information (name, description and version shown by Explorer and the Task
//! Manager). The resources are written here as a compiled resource file (`.res`), which the
//! MSVC linker accepts as it is: no resource compiler is needed.

use std::env;
use std::fs;
use std::path::PathBuf;

/// Path to the application icon embedded into the Windows executable.
const ICON: &str = "assets/variance.ico";

/// Win32 resource type for an individual icon image (`RT_ICON`).
const RT_ICON: u16 = 3;
/// Win32 resource type for a group icon directory (`RT_GROUP_ICON`).
const RT_GROUP_ICON: u16 = 14;
/// Win32 resource type for version information (`RT_VERSION`).
const RT_VERSION: u16 = 16;
/// Memory flags written by the resource compiler for discardable icon resources.
const MOVEABLE_DISCARDABLE: u16 = 0x1010;
/// Memory flags written by the resource compiler for pure version resources.
const MOVEABLE_PURE: u16 = 0x0030;
/// English (United States) language identifier (`MAKELANGID(LANG_ENGLISH, SUBLANG_ENGLISH_US)`).
const LANGUAGE: u16 = 0x0409;
/// Unicode UTF-16 code page identifier used in the version string table.
const CODE_PAGE: u16 = 1200;

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    println!("cargo:rerun-if-changed=build.rs");
    let windows = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "windows");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|v| v == "msvc");
    if !(windows && msvc) {
        return;
    }
    let ico = fs::read(ICON).expect("the icon of the application");
    let mut res = Resources::new();
    res.icon(&ico);
    res.version(&env::var("CARGO_PKG_VERSION").unwrap_or_default());
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("variance.res");
    fs::write(&out, res.0).expect("write the resource file");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

/// Content of a compiled resource file.
struct Resources(Vec<u8>);

impl Resources {
    /// A file starts with an empty entry.
    fn new() -> Self {
        let mut r = Self(Vec::new());
        r.entry(0, 0, 0, 0, &[]);
        r
    }

    /// One resource, designated by numbers (type and name).
    fn entry(&mut self, kind: u16, name: u16, flags: u16, language: u16, data: &[u8]) {
        let b = &mut self.0;
        b.extend((data.len() as u32).to_le_bytes());
        b.extend(32u32.to_le_bytes()); // size of this header
        b.extend([0xFF, 0xFF]);
        b.extend(kind.to_le_bytes());
        b.extend([0xFF, 0xFF]);
        b.extend(name.to_le_bytes());
        b.extend(0u32.to_le_bytes()); // data version
        b.extend(flags.to_le_bytes());
        b.extend(language.to_le_bytes());
        b.extend(0u32.to_le_bytes()); // version
        b.extend(0u32.to_le_bytes()); // characteristics
        b.extend(data);
        pad(b);
    }

    /// The images of an `.ico` file (one resource each) and the icon gathering them.
    fn icon(&mut self, ico: &[u8]) {
        let word = |i: usize| u16::from_le_bytes([ico[i], ico[i + 1]]);
        let dword = |i: usize| u32::from_le_bytes([ico[i], ico[i + 1], ico[i + 2], ico[i + 3]]);
        assert!(ico.len() >= 6 && word(2) == 1, "{ICON} is not an icon file");
        let count = word(4);
        let mut group = Vec::new();
        group.extend(0u16.to_le_bytes());
        group.extend(1u16.to_le_bytes());
        group.extend(count.to_le_bytes());
        for k in 0..count {
            let e = 6 + 16 * k as usize;
            let (size, offset) = (dword(e + 8) as usize, dword(e + 12) as usize);
            let id = k + 1;
            self.entry(RT_ICON, id, MOVEABLE_DISCARDABLE, LANGUAGE, &ico[offset..offset + size]);
            // Width, height, colors, reserved, planes, bits per pixel, size; then the number
            // of the image instead of its position in the file.
            group.extend(&ico[e..e + 12]);
            group.extend(id.to_le_bytes());
        }
        self.entry(RT_GROUP_ICON, 1, MOVEABLE_DISCARDABLE, LANGUAGE, &group);
    }

    /// Version information.
    fn version(&mut self, version: &str) {
        let mut parts = version.split(['.', '-', '+']).map(|p| p.parse::<u32>().unwrap_or(0));
        let (major, minor, patch) =
            (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0));
        let ms = (major << 16) | (minor & 0xFFFF);
        let ls = (patch & 0xFFFF) << 16;
        let mut fixed = Vec::new();
        for v in [
            0xFEEF_04BD, // signature
            0x0001_0000, // structure version
            ms,          // file version
            ls,
            ms, // product version
            ls,
            0x3F,        // meaningful flags
            0,           // flags
            0x0004_0004, // Windows NT, 32 bits and more
            1,           // application
            0,           // subtype
            0,           // date
            0,
        ] {
            fixed.extend(u32::to_le_bytes(v));
        }
        let strings: Vec<Vec<u8>> = [
            ("FileDescription", "Variance"),
            ("FileVersion", version),
            ("InternalName", "variance"),
            ("OriginalFilename", "variance.exe"),
            ("ProductName", "Variance"),
            ("ProductVersion", version),
        ]
        .iter()
        .map(|(k, v)| {
            let text = utf16z(v);
            block(k, &text, (text.len() / 2) as u16, true, &[])
        })
        .collect();
        let key = format!("{LANGUAGE:04X}{CODE_PAGE:04X}");
        let table = block(&key, &[], 0, true, &strings);
        let string_info = block("StringFileInfo", &[], 0, true, &[table]);
        let mut translation = Vec::new();
        translation.extend(LANGUAGE.to_le_bytes());
        translation.extend(CODE_PAGE.to_le_bytes());
        let var = block("Translation", &translation, 4, false, &[]);
        let var_info = block("VarFileInfo", &[], 0, true, &[var]);
        let info =
            block("VS_VERSION_INFO", &fixed, fixed.len() as u16, false, &[string_info, var_info]);
        self.entry(RT_VERSION, 1, MOVEABLE_PURE, LANGUAGE, &info);
    }
}

/// A block of the version information: length, length of the value (in characters for
/// text), type, key, value, then the children, each aligned on 4 bytes.
fn block(key: &str, value: &[u8], value_len: u16, text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0u8; 2];
    b.extend(value_len.to_le_bytes());
    b.extend(u16::from(text).to_le_bytes());
    b.extend(utf16z(key));
    pad(&mut b);
    b.extend(value);
    for c in children {
        pad(&mut b);
        b.extend(c);
    }
    let len = b.len() as u16;
    b[..2].copy_from_slice(&len.to_le_bytes());
    b
}

/// Text in UTF-16 followed by a null character.
fn utf16z(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// Pads `b` with trailing zero bytes up to the next 4-byte (`DWORD`) boundary.
fn pad(b: &mut Vec<u8>) {
    while !b.len().is_multiple_of(4) {
        b.push(0);
    }
}
