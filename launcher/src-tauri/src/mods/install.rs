//! Update a mod the player linked to a repository by hand, and switch back.
//! Mods that Cider added as a whole are in packages.rs.
//! Every replaced file is kept, and a change that fails part way is undone.
//! Nothing here loads or runs a mod.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{State, async_runtime};

use super::{
    ModList, archive, ext_is, list, metadata, native_kind, packages,
    place::{NO_MOD, NOT_A_MOD, UNPLACED, is_config, windows_x64},
    read_optional, runtime_file, safe_name,
    updates::{self, CHANGED, Source, managed, releases},
};
use crate::{Launcher, Reply, change_mod, config::Config, platform, reply, settings};

const REGISTRY: &str = "mod-installs.json";
pub(super) const BACKUPS: &str = "mod-backups";
const MAX_REGISTRY: u64 = 4 * 1024 * 1024;
const MAX_FILE: u64 = releases::MAX_DOWNLOAD;
const STORAGE: &str = "Could not read or save the mod history.";
const NO_ASSET: &str = "The new release has no file with this mod's name. Get it from its page.";

/// Where a mod came from, for the page.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct Origin {
    /// The site's host name. Empty when it is not known.
    from: String,
    /// Whether there is a page to open.
    page: bool,
    /// Seconds since 1970, or 0.
    added: u64,
    /// The version of the kept file. Empty when it has none.
    previous: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct Record {
    #[serde(default)]
    from: String,
    #[serde(default)]
    page: String,
    #[serde(default)]
    added: u64,
    #[serde(default)]
    previous: Option<Previous>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Previous {
    version: String,
    /// A name inside the backup folder.
    file: String,
}

type Records = BTreeMap<PathBuf, Record>;

pub(super) fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn load(base: &Path) -> Result<Records> {
    match read_optional(&base.join(REGISTRY), MAX_REGISTRY).map_err(|_| anyhow::anyhow!(STORAGE))? {
        Some(bytes) => serde_json::from_slice(&bytes).map_err(|_| anyhow::anyhow!(STORAGE)),
        None => Ok(Records::new()),
    }
}

fn save(base: &Path, records: &Records) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(records)?;
    ensure!(bytes.len() as u64 <= MAX_REGISTRY, STORAGE);
    settings::atomic_write(&base.join(REGISTRY), &bytes).map_err(|_| anyhow::anyhow!(STORAGE))
}

/// Names in the backup folder that a mod can still go back to.
pub(super) fn backups_in_use(base: &Path) -> Result<BTreeSet<String>> {
    Ok(load(base)?
        .into_values()
        .filter_map(|r| r.previous)
        .map(|p| p.file)
        .collect())
}

/// Drop what was recorded for single files that are part of a whole mod now.
pub(super) fn forget<'a>(base: &Path, keys: impl Iterator<Item = &'a PathBuf>) -> Result<()> {
    let (mut records, mut sources) = (load(base)?, updates::load(base)?);
    let before = (records.len(), sources.len());
    for key in keys {
        records.remove(key);
        sources.remove(key);
    }
    if before != (records.len(), sources.len()) {
        updates::save(base, &sources)?;
        save(base, &records)?;
    }
    Ok(())
}

fn https(url: &str) -> Option<(String, String)> {
    let url = reqwest::Url::parse(url.trim()).ok()?;
    let host = url.host_str()?.trim_start_matches("www.").to_owned();
    (url.scheme() == "https" && url.username().is_empty() && url.password().is_none())
        .then(|| (host, url.into()))
}

/// Windows notes the site a browser saved a file from beside the file.
/// Prefer the page over the download server.
fn marked(mark: &str) -> (String, String) {
    let value = |key: &str| mark.lines().find_map(|line| line.trim().strip_prefix(key));
    let page = value("ReferrerUrl=").and_then(https);
    let file = value("HostUrl=").and_then(https);
    match (page, file) {
        (Some(page), _) => page,
        (None, Some((host, _))) => (host, String::new()),
        _ => Default::default(),
    }
}

pub(super) fn downloaded_from(path: &Path) -> (String, String) {
    if !cfg!(windows) {
        return Default::default();
    }
    let mut stream = path.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    let mut mark = Vec::new();
    if let Ok(file) = fs::File::open(stream) {
        let _ = file.take(16 * 1024).read_to_end(&mut mark);
    }
    marked(&String::from_utf8_lossy(&mark))
}

/// The site and page. What was recorded at the download beats a link made by hand.
fn whence(record: &Record, path: &Path, source: Option<&Source>) -> (String, String) {
    if !record.from.is_empty() {
        return (record.from.clone(), record.page.clone());
    }
    match source.and_then(|s| releases::page(&s.repo).ok()) {
        Some((page, host)) => (host, page),
        None => downloaded_from(path),
    }
}

pub(super) fn origin(base: &Path, path: &Path, key: &Path, source: Option<&Source>) -> Origin {
    let record = load(base)
        .ok()
        .and_then(|mut all| all.remove(key))
        .unwrap_or_default();
    let (from, page) = whence(&record, path, source);
    Origin {
        from,
        page: !page.is_empty(),
        added: record.added,
        previous: record.previous.map(|p| p.version),
    }
}

struct File {
    name: String,
    bytes: Vec<u8>,
}

fn is_mod(name: &str) -> bool {
    native_kind(name).is_some() || ext_is(name, "luau")
}

fn is_document(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [
        "txt", "md", "pdf", "html", "url", "png", "jpg", "jpeg", "webp", "gif",
    ]
    .iter()
    .any(|ext| ext_is(&name, ext))
        || matches!(
            name.as_str(),
            "license" | "licence" | "readme" | "changelog" | "copying"
        )
}

/// The files a download would add. Refuse anything that needs more than
/// copying into one folder, rather than leave half a mod behind.
fn unpack(name: &str, bytes: Vec<u8>) -> Result<Vec<File>> {
    let mut files: Vec<File> = Vec::new();
    let mut folder = None;
    for entry in archive::open(name, bytes)? {
        let (parent, file) = entry.path.rsplit_once('/').unwrap_or(("", &entry.path));
        if is_document(file) {
            continue;
        }
        ensure!(is_mod(file) || is_config(file), UNPLACED);
        ensure!(
            folder.get_or_insert_with(|| parent.to_owned()) == parent,
            UNPLACED
        );
        ensure!(!runtime_file(file), UNPLACED);
        ensure!(
            native_kind(file).is_none() || windows_x64(&entry.bytes),
            NOT_A_MOD
        );
        files.push(File {
            name: file.to_owned(),
            bytes: entry.bytes,
        });
    }
    ensure!(files.iter().any(|f| is_mod(&f.name)), NO_MOD);
    // The mod first, then what goes with it.
    files.sort_by_key(|f| (!is_mod(&f.name), f.name.to_lowercase()));
    Ok(files)
}

struct Change {
    /// Path without the suffix of a mod that is switched off.
    key: PathBuf,
    /// Where the file is now, or goes.
    path: PathBuf,
    old: Option<Vec<u8>>,
    new: Vec<u8>,
}

fn same(a: &Path, b: &Path) -> bool {
    a == b
        || (cfg!(windows)
            && a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase())
}

/// Match the files with what is in `folder`. Settings files that exist stay as they are.
fn plan(list: &ModList, folder: &Path, files: Vec<File>, parked: bool) -> Result<Vec<Change>> {
    let managed = managed(list);
    let native = list.folders.iter().any(|f| f.path == folder);
    let mut changes = Vec::new();
    for file in files {
        let key = folder.join(&file.name);
        if let Some((path, key)) = managed.iter().find(|(_, known)| same(known, &key)) {
            let old = read_optional(path, MAX_FILE)?.context(CHANGED)?;
            changes.push(Change {
                key: key.clone(),
                path: path.clone(),
                old: Some(old),
                new: file.bytes,
            });
            continue;
        }
        if is_config(&file.name) {
            if metadata(&key)?.is_none() {
                changes.push(Change {
                    path: key.clone(),
                    key,
                    old: None,
                    new: file.bytes,
                });
            }
            continue;
        }
        ensure!(native && native_kind(&file.name).is_some(), UNPLACED);
        // A second copy under any suffix would be a conflict.
        for suffix in ["", ".off", ".disabled"] {
            let copy = folder.join(format!("{}{suffix}", file.name));
            ensure!(
                metadata(&copy)?.is_none(),
                "This mod is in the folder more than once. Remove a copy first."
            );
        }
        let path = if parked {
            folder.join(format!("{}.disabled", file.name))
        } else {
            key.clone()
        };
        changes.push(Change {
            key,
            path,
            old: None,
            new: file.bytes,
        });
    }
    Ok(changes)
}

fn undo(done: &[Change]) {
    for change in done.iter().rev() {
        let _ = match &change.old {
            Some(old) => settings::atomic_write(&change.path, old),
            None => fs::remove_file(&change.path).map_err(Into::into),
        };
    }
}

pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Keep the old files, write the new ones, then record it. `version` is the
/// one a linked repository now has installed, when it is known.
fn apply(
    base: &Path,
    mut changes: Vec<Change>,
    from: (String, String),
    version: Option<&str>,
) -> Result<()> {
    changes.retain(|c| c.old.as_ref() != Some(&c.new));
    let mut sources = updates::load(base)?;
    let mut records = load(base)?;
    let backups = base.join(BACKUPS);
    let mut stale = Vec::new();
    for change in &changes {
        let source = sources.get_mut(&change.key);
        let record = records.entry(change.key.clone()).or_default();
        if let Some(old) = &change.old {
            let hash = sha256(old);
            let file = format!(
                "{}-{}",
                &sha256(change.key.to_string_lossy().as_bytes())[..16],
                &hash[..16]
            );
            fs::create_dir_all(&backups).map_err(|_| anyhow::anyhow!(STORAGE))?;
            settings::atomic_write(&backups.join(&file), old)
                .map_err(|_| anyhow::anyhow!(STORAGE))?;
            let version = source
                .as_ref()
                .map(|s| s.version.clone())
                .unwrap_or_default();
            if let Some(before) = record.previous.replace(Previous {
                version,
                file: file.clone(),
            }) && before.file != file
            {
                stale.push(before.file);
            }
        }
        // A file added by hand has no known version.
        if let Some(source) = source {
            source.version = version.unwrap_or_default().to_owned();
        }
        if !from.0.is_empty() || change.old.is_none() {
            (record.from, record.page) = from.clone();
        }
        record.added = now();
    }
    for (i, change) in changes.iter().enumerate() {
        if settings::atomic_write(&change.path, &change.new).is_err() {
            undo(&changes[..i]);
            bail!("Could not replace the mod. Close the game and try again.");
        }
    }
    let before = updates::load(base)?;
    if let Err(e) = updates::save(base, &sources).and_then(|()| save(base, &records)) {
        undo(&changes);
        let _ = updates::save(base, &before);
        return Err(e);
    }
    for file in stale {
        // Only names this module made. A leftover costs space, nothing else.
        if safe_name(&file) {
            let _ = fs::remove_file(backups.join(file));
        }
    }
    Ok(())
}

fn pick<'a>(assets: &'a [releases::Asset], name: &str) -> Result<&'a releases::Asset> {
    let zips: Vec<_> = assets.iter().filter(|a| ext_is(&a.name, "zip")).collect();
    assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(name))
        .or(if let [zip] = zips[..] {
            Some(zip)
        } else {
            None
        })
        .context(NO_ASSET)
}

struct Fetched {
    key: PathBuf,
    source: Source,
    tag: String,
    files: Vec<File>,
}

fn fetch(base: &Path, config: &Config, path: &Path) -> Result<Fetched> {
    let key = managed(&list(config)).remove(path).context(CHANGED)?;
    let source = updates::load(base)?.remove(&key).context(CHANGED)?;
    let name = key.file_name().and_then(|n| n.to_str()).context(CHANGED)?;
    let release = releases::latest(&source.repo)?;
    let asset = pick(&release.assets, name)?;
    let bytes = releases::download(&source.repo, asset, &|_| ())?;
    packages::guarded(&bytes)?;
    let files = unpack(&asset.name, bytes)?;
    ensure!(
        files.iter().any(|f| f.name.eq_ignore_ascii_case(name)),
        NO_ASSET
    );
    Ok(Fetched {
        key,
        source,
        tag: release.tag,
        files,
    })
}

/// Returns the version now installed.
fn update(base: &Path, config: &Config, path: &Path, fetched: Fetched) -> Result<String> {
    // The download took a while. The mod and its link must be the same as before.
    let list = list(config);
    let key = managed(&list).remove(path).context(CHANGED)?;
    ensure!(
        key == fetched.key && updates::load(base)?.get(&key) == Some(&fetched.source),
        CHANGED
    );
    let folder = key.parent().context(CHANGED)?;
    let changes = plan(&list, folder, fetched.files, path != key)?;
    let (page, host) = releases::page(&fetched.source.repo)?;
    apply(base, changes, (host, page), Some(&fetched.tag))?;
    // The same file under a newer tag still counts as that version.
    let mut sources = updates::load(base)?;
    if let Some(source) = sources.get_mut(&key).filter(|s| s.version != fetched.tag) {
        source.version = fetched.tag.clone();
        updates::save(base, &sources)?;
    }
    Ok(fetched.tag)
}

/// Swap the mod with its kept file. Doing it twice changes nothing.
fn restore(base: &Path, config: &Config, path: &Path) -> Result<()> {
    let key = managed(&list(config)).remove(path).context(CHANGED)?;
    let previous = load(base)?
        .remove(&key)
        .and_then(|r| r.previous)
        .context(STORAGE)?;
    ensure!(safe_name(&previous.file), STORAGE);
    let new =
        read_optional(&base.join(BACKUPS).join(&previous.file), MAX_FILE)?.context(STORAGE)?;
    ensure!(
        previous
            .file
            .ends_with(&format!("-{}", &sha256(&new)[..16])),
        STORAGE
    );
    let old = read_optional(path, MAX_FILE)?.context(CHANGED)?;
    if old == new {
        bail!("{CHANGED}");
    }
    let change = Change {
        key,
        path: path.to_owned(),
        old: Some(old),
        new,
    };
    apply(
        base,
        vec![change],
        Default::default(),
        Some(&previous.version),
    )
}

async fn blocking<T: Send + 'static>(run: impl FnOnce() -> Reply<T> + Send + 'static) -> Reply<T> {
    async_runtime::spawn_blocking(run)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn update_mod(
    state: State<'_, Launcher>,
    config: Config,
    path: PathBuf,
) -> Reply<String> {
    let state = state.inner().clone();
    blocking(move || {
        // Play and the other pages stay usable during the download.
        let fetched = reply(fetch(&state.base, &config, &path))?;
        change_mod(&state, || {
            platform::ready(&state.base)?;
            update(&state.base, &config, &path, fetched)
        })
    })
    .await
}

#[tauri::command]
pub async fn restore_mod(state: State<'_, Launcher>, config: Config, path: PathBuf) -> Reply<()> {
    let state = state.inner().clone();
    blocking(move || {
        change_mod(&state, || {
            platform::ready(&state.base)?;
            restore(&state.base, &config, &path)
        })
    })
    .await
}

#[tauri::command]
pub fn open_mod_page(state: State<'_, Launcher>, config: Config, path: PathBuf) -> Reply<()> {
    reply((|| {
        let key = managed(&list(&config)).remove(&path).context(CHANGED)?;
        let record = load(&state.base)?.remove(&key).unwrap_or_default();
        let (_, page) = whence(&record, &path, updates::load(&state.base)?.get(&key));
        let (_, page) = https(&page).context(CHANGED)?;
        platform::open(page.as_ref())
    })())
}

#[cfg(test)]
mod tests;
