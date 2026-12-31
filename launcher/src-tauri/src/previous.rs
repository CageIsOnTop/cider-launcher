//! Cider was first released from VODKA's folder under the user's application data. The first start
//! under its own name copies that folder's settings and benchmark history. Saves and caches can be
//! very large, so they stay where they are and the copied settings keep pointing at them.
//! The old folder is never changed.

use std::{fs, path::Path};

use anyhow::{Context, Result};
use serde_json::Value;

pub(crate) const FOLDER: &str = "app.skuza.vodka";
const CONFIG: &str = "launcher-config.json";
const LEFT: &[&str] = &["data", "cache", "logs", "webview", "EBWebView", CONFIG];

pub(crate) fn import(base: &Path, old: &Path, beside: Option<&Path>) -> Result<bool> {
    if base.join(CONFIG).exists() || !old.join(CONFIG).is_file() {
        return Ok(false);
    }
    let text = fs::read_to_string(old.join(CONFIG)).context("Reading the previous settings")?;
    let mut config: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).context("Reading the previous settings")?;
    fs::create_dir_all(base)?;
    if let Some(paths) = config.get_mut("paths").and_then(Value::as_object_mut) {
        for (key, folder) in [("dataDir", "data"), ("cacheDir", "cache")] {
            let folder = old.join(folder);
            if paths.get(key).and_then(Value::as_str).is_none_or(str::is_empty) && folder.is_dir() {
                paths.insert(key.into(), folder.to_string_lossy().into());
            }
        }
        let core = paths.get("larpExe").and_then(Value::as_str).map(Path::new).and_then(Path::file_name);
        if core.is_some_and(|name| name.eq_ignore_ascii_case("vodka.exe") || name.eq_ignore_ascii_case("larp.exe")) {
            let own = beside.map(|dir| dir.join("cider.exe")).filter(|file| file.is_file());
            paths.insert("larpExe".into(), own.unwrap_or_default().to_string_lossy().into());
        }
    }
    copy(old, base, LEFT)?;
    // Last, so a start that stops halfway copies again.
    crate::settings::atomic_write(&base.join(CONFIG), &serde_json::to_vec_pretty(&config)?)?;
    Ok(true)
}

fn copy(from: &Path, to: &Path, left: &[&str]) -> Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if left.iter().any(|skip| name.eq_ignore_ascii_case(skip)) {
            continue;
        }
        let kind = entry.file_type()?;
        let target = to.join(if name == "vodka.json" { "cider.json".into() } else { name });
        if kind.is_dir() {
            fs::create_dir_all(&target)?;
            copy(&entry.path(), &target, &[])?;
        } else if kind.is_file() && !target.exists() {
            fs::copy(entry.path(), &target).with_context(|| format!("Copying {}", entry.path().display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_start_brings_settings_and_leaves_saves_in_place() {
        let temp = tempfile::tempdir().unwrap();
        let (old, base, install) = (temp.path().join(FOLDER), temp.path().join("new"), temp.path().join("install"));
        for dir in [old.join("data"), old.join("cache"), old.join("benchmarks/run"), install.clone()] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(old.join("data/save"), "save").unwrap();
        fs::write(old.join("benchmarks/run/vodka.json"), "{}").unwrap();
        fs::write(old.join("playtime.json"), "1").unwrap();
        fs::write(install.join("cider.exe"), "MZ").unwrap();
        let before = r#"{"theme":"ocean","paths":{"larpExe":"C:\\Old\\VODKA.exe","dataDir":"","cacheDir":"D:\\Mine"}}"#;
        fs::write(old.join(CONFIG), format!("\u{feff}{before}")).unwrap();

        assert!(import(&base, &old, Some(&install)).unwrap());
        let config: Value = serde_json::from_slice(&fs::read(base.join(CONFIG)).unwrap()).unwrap();
        assert_eq!(config["theme"], "ocean");
        assert_eq!(config["paths"]["larpExe"], install.join("cider.exe").to_string_lossy().as_ref());
        assert_eq!(config["paths"]["dataDir"], old.join("data").to_string_lossy().as_ref());
        assert_eq!(config["paths"]["cacheDir"], "D:\\Mine");
        assert!(base.join("benchmarks/run/cider.json").is_file() && base.join("playtime.json").is_file());
        assert!(!base.join("data").exists() && !base.join("cache").exists());
        assert!(old.join("data/save").is_file() && old.join("benchmarks/run/vodka.json").is_file());

        // Later starts keep what the player has changed since.
        fs::write(base.join(CONFIG), "{}").unwrap();
        assert!(!import(&base, &old, Some(&install)).unwrap());
        assert_eq!(fs::read(base.join(CONFIG)).unwrap(), b"{}");
    }

    #[test]
    fn nothing_happens_without_earlier_settings_or_with_unreadable_ones() {
        let temp = tempfile::tempdir().unwrap();
        let (old, base) = (temp.path().join(FOLDER), temp.path().join("new"));
        assert!(!import(&base, &old, None).unwrap());
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join(CONFIG), "{").unwrap();
        assert!(import(&base, &old, None).is_err());
        assert!(!base.exists());
    }
}
