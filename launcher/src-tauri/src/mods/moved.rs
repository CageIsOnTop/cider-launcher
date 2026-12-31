//! What Cider keeps about mods names whole paths. When the player moves or renames the Cider
//! folder, those records follow it. The mod folders themselves are only looked at.
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use anyhow::Result;
use serde_json::{Map, Value};

use super::{packages, read_optional};
use crate::{config::Config, settings};

const RECORDS: [&str; 5] = [
    "mod-packages.json",
    "mod-installs.json",
    "mod-sources.json",
    "mod-profiles.json",
    "mod-search.json",
];
const LIMIT: u64 = 32 * 1024 * 1024;

/// Every path in a record. A folder with a list of names stands for the files in it.
fn paths(value: &Value, into: &mut BTreeSet<PathBuf>) {
    let mut note = |text: &str, names: &[Value]| {
        let path = Path::new(text);
        if !path.is_absolute() {
            return;
        }
        into.insert(path.to_owned());
        into.extend(names.iter().filter_map(Value::as_str).map(|n| path.join(n)));
    };
    match value {
        Value::String(text) => note(text, &[]),
        Value::Array(items) => items.iter().for_each(|item| paths(item, into)),
        Value::Object(items) => {
            for (key, item) in items {
                note(key, item.as_array().map_or(&[], Vec::as_slice));
            }
            items.values().for_each(|item| paths(item, into));
        }
        _ => {}
    }
}

fn renamed(text: &str, old: &Path, new: &Path) -> Option<String> {
    let rest = Path::new(text).strip_prefix(old).ok()?;
    let path = if rest.as_os_str().is_empty() {
        new.to_owned()
    } else {
        new.join(rest)
    };
    path.to_str().map(str::to_owned)
}

fn rewrite(value: Value, old: &Path, new: &Path) -> Value {
    match value {
        Value::String(text) => Value::String(renamed(&text, old, new).unwrap_or(text)),
        Value::Array(items) => items
            .into_iter()
            .map(|item| rewrite(item, old, new))
            .collect(),
        Value::Object(items) => {
            let mut all = Map::new();
            let mut followed = Vec::new();
            for (key, item) in items {
                let item = rewrite(item, old, new);
                match renamed(&key, old, new) {
                    Some(key) => followed.push((key, item)),
                    None => {
                        all.insert(key, item);
                    }
                }
            }
            // What was recorded in the new place since then is newer.
            for (key, item) in followed {
                all.entry(key).or_insert(item);
            }
            Value::Object(all)
        }
        value => value,
    }
}

fn records(base: &Path) -> Vec<(PathBuf, Value)> {
    RECORDS
        .iter()
        .filter_map(|file| {
            let path = base.join(file);
            let bytes = read_optional(&path, LIMIT).ok()??;
            Some((path, serde_json::from_slice(&bytes).ok()?))
        })
        .collect()
}

/// The folder Cider was in before: it has no core any more, and a mod recorded in it is at the
/// same place in the present folder.
fn before(records: &[(PathBuf, Value)], exe: &Path) -> Option<PathBuf> {
    let (dir, name) = (exe.parent()?, exe.file_name()?);
    let mut all = BTreeSet::new();
    records.iter().for_each(|(_, value)| paths(value, &mut all));
    let gone = |old: &Path| {
        !old.join(name).is_file()
            // Only written differently, such as in other letter case.
            || old
                .canonicalize()
                .is_ok_and(|old| dir.canonicalize().is_ok_and(|dir| dir == old))
    };
    all.iter()
        .filter(|path| !path.starts_with(dir))
        .find_map(|path| {
            let parts: Vec<_> = path.components().collect();
            // One name alone, such as `Rain.ini`, could be anywhere.
            (1..parts.len().saturating_sub(1)).find_map(|at| {
                let old: PathBuf = parts[..at].iter().collect();
                let rest: PathBuf = parts[at..].iter().collect();
                let here = packages::physical(&dir.join(rest)).is_ok_and(|file| file.is_some());
                (old.is_absolute() && here && gone(&old)).then_some(old)
            })
        })
}

pub(crate) fn needed(base: &Path, config: &Config) -> bool {
    before(&records(base), &config.paths.larp_exe).is_some()
}

pub(crate) fn follow(base: &Path, config: &Config) -> Result<()> {
    let exe = &config.paths.larp_exe;
    let Some(new) = exe.parent() else {
        return Ok(());
    };
    // Moved more than once, there can be records from each place.
    for _ in 0..8 {
        let records = records(base);
        let Some(old) = before(&records, exe) else {
            break;
        };
        for (path, value) in records {
            let next = rewrite(value.clone(), &old, new);
            if next != value {
                settings::atomic_write(&path, &serde_json::to_vec_pretty(&next)?)?;
            }
        }
    }
    Ok(())
}
