//! Finds game folders and reads their metadata. Strictly read only.

use crate::elf::{self, Kind};
use crate::fsutil::{self, Ctx};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_DEPTH: usize = 6;
const MAX_ICON: u64 = 4 << 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleInfo {
    pub path: String,
    pub kind: Kind,
    pub sdk_major: Option<u8>,
    pub size: u64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameInfo {
    pub path: String,
    pub title: String,
    pub title_id: Option<String>,
    pub content_id: Option<String>,
    pub version: Option<String>,
    /// SDK major version, from `eboot.bin` when readable, else `param.json`.
    pub sdk_major: Option<u8>,
    pub param_sdk: Option<String>,
    /// Only set when `param.json` states a plausible value.
    pub required_firmware: Option<String>,
    pub has_eboot: bool,
    pub has_param_json: bool,
    pub has_param_sfo: bool,
    pub has_icon: bool,
    pub size: u64,
    pub file_count: u64,
    pub executables: Vec<ModuleInfo>,
    pub warnings: Vec<String>,
}

/// `PPSA12345`: four capitals and five digits. Used as a folder name, so strict.
pub fn is_title_id(s: &str) -> bool {
    s.len() == 9 && s.bytes().enumerate().all(|(i, b)| if i < 4 { b.is_ascii_uppercase() } else { b.is_ascii_digit() })
}

/// `UP9000-PPSA00000_00-XXXXXXXXXXXXXXXX`
pub fn is_content_id(s: &str) -> bool {
    let b = s.as_bytes();
    let upper = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_uppercase);
    let digit = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    b.len() == 36
        && upper(0..2)
        && digit(2..6)
        && b[6] == b'-'
        && upper(7..11)
        && digit(11..16)
        && &b[16..20] == b"_00-"
        && b[20..].iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

/// Folders worth analysing: any with `eboot.bin` or `sce_sys/param.json`.
pub fn discover(root: &Path, max_depth: usize) -> Vec<PathBuf> {
    fn visit(dir: &Path, depth: usize, max: usize, found: &mut Vec<PathBuf>) {
        if dir.join("eboot.bin").is_file() || dir.join("sce_sys/param.json").is_file() {
            found.push(dir.to_path_buf());
            return;
        }
        if depth >= max {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let hidden = entry.file_name().to_string_lossy().starts_with('.') || entry.file_name() == fsutil::WORK_DIR;
            if !hidden && entry.file_type().is_ok_and(|t| t.is_dir()) {
                visit(&entry.path(), depth + 1, max, found);
            }
        }
    }
    let mut found = Vec::new();
    visit(root, 0, max_depth, &mut found);
    found.sort();
    found
}

/// True for files that are candidates for SDK patching.
pub fn is_module_path(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    let skipped_dir = lower
        .split('/')
        .rev()
        .skip(1)
        .any(|part| part == "sce_sys" || part == "decrypted" || part.starts_with("fakelib"));
    !skipped_dir && (lower == "eboot.bin" || [".elf", ".self", ".prx", ".sprx"].iter().any(|e| lower.ends_with(e)))
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_string).filter(|s| !s.is_empty())
}

/// `"0x0900000000000000"` to `(9, "9.00")`; implausible values are ignored.
pub fn parse_version_word(s: &str) -> Option<(u8, String)> {
    let hex = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"))?;
    if hex.len() < 4 || !hex.bytes().take(4).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let major: u8 = hex[..2].parse().ok()?;
    (1..=20).contains(&major).then(|| (major, format!("{major}.{}", &hex[2..4])))
}

/// Minimal `param.sfo` reader for the few string keys we show.
fn parse_sfo(data: &[u8]) -> Option<Vec<(String, String)>> {
    let u32_at = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
    let text_at = |at: usize, max: usize| {
        let slice = data.get(at..at.checked_add(max)?.min(data.len()))?;
        let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
        Some(String::from_utf8_lossy(&slice[..end]).into_owned())
    };
    if data.get(..4)? != b"\0PSF" {
        return None;
    }
    let (keys, values, count) = (u32_at(8)?, u32_at(12)?, u32_at(16)?);
    let mut out = Vec::new();
    for i in 0..count.min(256) {
        let entry = 20 + i * 16;
        let key_at = u16::from_le_bytes(data.get(entry..entry + 2)?.try_into().ok()?) as usize;
        let format = u16::from_le_bytes(data.get(entry + 2..entry + 4)?.try_into().ok()?);
        if format == 0x0404 {
            continue; // integer
        }
        let key = text_at(keys + key_at, 128)?;
        out.push((key, text_at(values + u32_at(entry + 12)?, u32_at(entry + 4)?)?));
    }
    Some(out)
}

pub fn icon(dir: &Path) -> Option<Vec<u8>> {
    let path = dir.join("sce_sys/icon0.png");
    let meta = fs::symlink_metadata(&path).ok()?;
    (meta.is_file() && meta.len() <= MAX_ICON).then(|| fs::read(path).ok())?
}

pub fn analyze(dir: &Path, ctx: &Ctx) -> Result<GameInfo> {
    let tree = fsutil::walk(dir).with_context(|| format!("scanning {}", dir.display()))?;
    let mut info = GameInfo {
        path: dir.to_string_lossy().into_owned(),
        size: tree.total,
        file_count: tree.files.len() as u64,
        ..Default::default()
    };
    let has = |p: &str| tree.files.iter().any(|f| f.path == p);
    info.has_eboot = has("eboot.bin");
    info.has_param_json = has("sce_sys/param.json");
    info.has_param_sfo = has("sce_sys/param.sfo");
    info.has_icon = has("sce_sys/icon0.png");

    if info.has_param_json {
        match fsutil::read_json::<Value>(&dir.join("sce_sys/param.json")) {
            Ok(param) => {
                info.content_id = text(&param, "contentId");
                info.title_id = text(&param, "titleId");
                info.version = text(&param, "contentVersion").or_else(|| text(&param, "masterVersion"));
                if let Some(localized) = param.get("localizedParameters") {
                    let language = text(localized, "defaultLanguage").unwrap_or_else(|| "en-US".into());
                    info.title = [language.as_str(), "en-US"]
                        .iter()
                        .find_map(|l| localized.get(*l).and_then(|v| text(v, "titleName")))
                        .unwrap_or_default();
                }
                info.param_sdk = text(&param, "sdkVersion").and_then(|s| parse_version_word(&s)).map(|v| v.1);
                info.required_firmware =
                    text(&param, "requiredSystemSoftwareVersion").and_then(|s| parse_version_word(&s)).map(|v| v.1);
            }
            Err(error) => info.warnings.push(format!("param.json could not be read: {error:#}")),
        }
    } else if info.has_param_sfo {
        let data = fs::read(dir.join("sce_sys/param.sfo"))?;
        match parse_sfo(&data) {
            Some(entries) => {
                for (key, value) in entries {
                    match key.as_str() {
                        "TITLE" => info.title = value,
                        "TITLE_ID" => info.title_id = Some(value),
                        "CONTENT_ID" => info.content_id = Some(value),
                        "APP_VER" => info.version = Some(value),
                        _ => {}
                    }
                }
                info.warnings.push("param.sfo only (PS4-style metadata); PS5 packaging needs param.json".into());
            }
            None => info.warnings.push("param.sfo could not be read".into()),
        }
    } else {
        info.warnings.push("no param.json or param.sfo".into());
    }

    if info.title_id.as_deref().is_some_and(|id| !is_title_id(id)) {
        info.warnings.push("title ID has an unexpected format and was ignored".into());
        info.title_id = None;
    }
    if info.title_id.is_none() {
        // Fall back to the folder name, e.g. "PPSA12345-app".
        let name = dir.file_name().map(|n| n.to_string_lossy().to_uppercase()).unwrap_or_default();
        info.title_id = (0..name.len()).filter_map(|i| name.get(i..i + 9)).find(|s| is_title_id(s)).map(str::to_string);
    }
    if info.title.is_empty() {
        info.title = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    }

    for file in tree.files.iter().filter(|f| is_module_path(&f.path)) {
        ctx.check()?;
        let module = elf::inspect(&fs::read(fsutil::safe_join(dir, &file.path)?)?);
        info.executables.push(ModuleInfo {
            path: file.path.clone(),
            kind: module.kind,
            sdk_major: module.sdk_major(),
            size: file.size,
            note: module.note,
        });
    }
    let eboot_sdk = info.executables.iter().find(|m| m.path == "eboot.bin").and_then(|m| m.sdk_major);
    info.sdk_major = eboot_sdk.or_else(|| info.param_sdk.as_deref().and_then(|s| s.split('.').next()?.parse().ok()));
    if !info.has_eboot {
        info.warnings.push("no eboot.bin at the folder root".into());
    }
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_formats() {
        assert!(is_title_id("PPSA12345"));
        assert!(!is_title_id("../../etc"));
        assert!(is_content_id("UP9000-PPSA12345_00-ABCDEFGH01234567"));
        assert!(!is_content_id("UP9000-PPSA12345_00-abc"));
    }

    #[test]
    fn version_words() {
        assert_eq!(parse_version_word("0x0900000000000000"), Some((9, "9.00".into())));
        assert_eq!(parse_version_word("0x1050000000000000"), Some((10, "10.50".into())));
        assert_eq!(parse_version_word("0x0000000000000000"), None);
        assert_eq!(parse_version_word("0x9200000000000000"), None);
        assert_eq!(parse_version_word("garbage"), None);
    }

    #[test]
    fn module_paths() {
        assert!(is_module_path("eboot.bin"));
        assert!(is_module_path("sce_module/libc.prx"));
        assert!(!is_module_path("fakelib/libSceAgc.sprx"));
        assert!(!is_module_path("decrypted/eboot.bin"));
        assert!(!is_module_path("sce_sys/about/right.sprx"));
        assert!(!is_module_path("data/eboot.bin.txt"));
    }

    #[test]
    fn sfo_strings() {
        let mut d = b"\0PSF\x01\x01\0\0".to_vec();
        for v in [36u32, 48, 1] {
            d.extend(v.to_le_bytes());
        }
        d.extend(0u16.to_le_bytes());
        d.extend(0x0204u16.to_le_bytes());
        for v in [5u32, 8, 0] {
            d.extend(v.to_le_bytes());
        }
        d.extend(b"TITLE\0\0\0\0\0\0\0Game\0\0\0\0");
        assert_eq!(parse_sfo(&d), Some(vec![("TITLE".into(), "Game".into())]));
        assert_eq!(parse_sfo(&d[..22]), None);
    }
}
