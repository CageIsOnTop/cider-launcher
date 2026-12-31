//! Mods that Cider adds as a whole: every file a download brings, in the folders where it
//! belongs, with what it needs. A change is written down before the first file moves, so one
//! that fails or is cut off is undone. Nothing here loads or runs a mod.
//! The order of work and the safety rules follow Palm by signup098ezxs (MIT, see third-party/palm).
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State, async_runtime};

use super::{
    ModList, archive, catalog, check_dir, create_dir, ext_is, guard,
    install::{self, now, sha256},
    keys, list, metadata, native_kind,
    place::{self, Placed, Root},
    profiles, read_optional, runner, safe_name,
    updates::{self, CHANGED, managed, releases, switchable},
    vise_config, vise_root,
};
use crate::{Launcher, Reply, change_mod, config::Config, platform, reply, settings, updater};

const REGISTRY: &str = "mod-packages.json";
const JOURNAL: &str = "mod-change.json";
const MAX_REGISTRY: u64 = 32 * 1024 * 1024;
const MAX_FILE: u64 = 1024 * 1024 * 1024;
const STORAGE: &str = "Could not read or save the mod history.";
const WRITE: &str = "Could not replace the mod. Close the game and try again.";
const TWICE: &str = "This mod is in the folder more than once. Remove a copy first.";
pub(super) const VISE: &str = "vise";
const HOOK: &str = "vicehook";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub(super) struct Package {
    pub name: String,
    /// The host it was downloaded from. Empty when it is not known.
    pub from: String,
    pub page: String,
    /// Where updates come from when no list has the mod.
    pub repo: String,
    pub version: String,
    pub added: u64,
    pub needs: Vec<String>,
    pub keys: Vec<String>,
    /// Paths as they are while the mod is on, with the checksum of what was added.
    pub files: BTreeMap<PathBuf, String>,
    pub previous: Option<Previous>,
    /// The player's own files that a part of this mod took the place of, in the backup folder.
    pub replaced: BTreeMap<PathBuf, String>,
}

impl Package {
    /// Records from before `replaced` only know them until the first update.
    fn originals(&self) -> BTreeMap<PathBuf, String> {
        let mut originals = self.replaced.clone();
        if let Some(previous) = self.previous.as_ref().filter(|p| p.files.is_empty()) {
            for (key, old) in &previous.saved {
                if let Some(old) = old {
                    originals.entry(key.clone()).or_insert_with(|| old.clone());
                }
            }
        }
        originals
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Previous {
    version: String,
    files: BTreeMap<PathBuf, String>,
    saved: Vec<Saved>,
}

/// What was at a changed path: a name in the backup folder, or nothing.
type Saved = (PathBuf, Option<String>);

pub(super) type Packages = BTreeMap<String, Package>;

pub(super) fn load(base: &Path) -> Result<Packages> {
    match read_optional(&base.join(REGISTRY), MAX_REGISTRY).map_err(|_| anyhow::anyhow!(STORAGE))? {
        Some(bytes) => serde_json::from_slice(&bytes).map_err(|_| anyhow::anyhow!(STORAGE)),
        None => Ok(Packages::new()),
    }
}

fn save(base: &Path, all: &Packages) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(all)?;
    ensure!(bytes.len() as u64 <= MAX_REGISTRY, STORAGE);
    settings::atomic_write(&base.join(REGISTRY), &bytes).map_err(|_| anyhow::anyhow!(STORAGE))
}

// ---- Folders and switches ----

struct Dirs {
    exe: PathBuf,
    mods: PathBuf,
    plugins: PathBuf,
    scripts: PathBuf,
    packages: PathBuf,
    extra: Option<PathBuf>,
}

impl Dirs {
    fn new(config: &Config) -> Result<Self> {
        let exe = runner(config)?.to_owned();
        let (plugins, scripts) = match vise_root(config)? {
            Some(dir) => {
                let settings = vise_config(dir)?;
                (settings.plugins, settings.scripts)
            }
            None => (exe.join("plugins"), exe.join("scripts")),
        };
        Ok(Self {
            packages: scripts.with_file_name("packages"),
            mods: exe.join("mods"),
            exe,
            plugins,
            scripts,
            extra: super::extra_dir(config).ok().flatten(),
        })
    }
    fn root(&self, root: Root) -> &Path {
        match root {
            Root::Exe => &self.exe,
            Root::Mods => &self.mods,
            Root::Plugins => &self.plugins,
            Root::Scripts => &self.scripts,
        }
    }
    fn key(&self, root: Root, rel: &str) -> PathBuf {
        let (root, rel) = match rel.split_once('/') {
            Some((top, rest)) if root == Root::Exe && top.eq_ignore_ascii_case("packages") => {
                (self.packages.as_path(), rest)
            }
            _ => (self.root(root), rel),
        };
        rel.split('/')
            .fold(root.to_owned(), |path, part| path.join(part))
    }
    /// The folder of the VISE package a file is part of, and where in it the file is.
    fn package<'a>(&self, key: &'a Path) -> Option<(&'a std::ffi::OsStr, PathBuf)> {
        let mut parts = key.strip_prefix(&self.packages).ok()?.components();
        let id = parts.next()?.as_os_str();
        let rest = parts.as_path();
        (!rest.as_os_str().is_empty()).then(|| (id, rest.to_owned()))
    }
    /// Where a file goes that is not there yet, beside the rest of a mod that may be off.
    fn fresh(&self, key: &Path, off: bool) -> PathBuf {
        let park = match self.package(key) {
            Some((id, _)) => {
                self.packages.join(".disabled").join(id).is_dir()
                    || (off && !self.packages.join(id).is_dir())
            }
            None => off && switched(self, key),
        };
        if park { parked(self, key) } else { key.to_owned() }
    }
    /// Take away the folders that are empty now that these files are gone.
    fn sweep(&self, gone: &[PathBuf]) {
        let roots: Vec<&Path> = [&self.exe, &self.mods, &self.plugins, &self.scripts]
            .into_iter()
            .chain(&self.extra)
            .map(|d| d.as_path())
            .chain(self.packages.parent())
            .collect();
        for path in gone {
            for dir in path.ancestors().skip(1).take_while(|d| !roots.contains(d)) {
                // Fails when something is in it.
                if fs::remove_dir(dir).is_err() {
                    break;
                }
            }
        }
    }
    /// How a person would write the place of a file.
    fn shown(&self, key: &Path) -> String {
        key.strip_prefix(&self.exe)
            .unwrap_or(key)
            .to_string_lossy()
            .replace('\\', "/")
    }
}

fn name(path: &Path) -> &str {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
}

/// Whether a loader picks the file up by itself, so it can be switched.
fn switched(dirs: &Dirs, key: &Path) -> bool {
    let dir = key.parent().unwrap_or(key);
    if let Some((_, rest)) = dirs.package(key) {
        rest == Path::new(place::MANIFEST)
    } else if dir == dirs.plugins {
        ext_is(name(key), "asi")
    } else if dir == dirs.scripts {
        ext_is(name(key), "luau")
    } else {
        (dir == dirs.mods || dirs.extra.as_deref() == Some(dir)) && native_kind(name(key)).is_some()
    }
}

/// Where a file goes when it is switched off.
fn parked(dirs: &Dirs, key: &Path) -> PathBuf {
    if let Some((id, rest)) = dirs.package(key) {
        return dirs.packages.join(".disabled").join(id).join(rest);
    }
    let dir = key.parent().unwrap_or(key);
    if dir == dirs.plugins || dir == dirs.scripts {
        dir.join(".disabled").join(name(key))
    } else {
        dir.join(format!("{}.disabled", name(key)))
    }
}

/// Every path a file can have, on or off.
fn places(key: &Path) -> Vec<PathBuf> {
    let (dir, file) = (key.parent().unwrap_or(key), name(key));
    let mut places = vec![key.to_owned()];
    if place::loadable(file) {
        places.extend([
            dir.join(format!("{file}.off")),
            dir.join(format!("{file}.disabled")),
            dir.join(".disabled").join(file),
        ]);
    }
    // A VISE package is parked with its whole folder. Any folder may be called `packages`, but
    // only below the right one is there such a file.
    let parts: Vec<_> = key.components().collect();
    for at in 0..parts.len().saturating_sub(2) {
        if parts[at].as_os_str().eq_ignore_ascii_case("packages") {
            let root: PathBuf = parts[..=at].iter().collect();
            let rest: PathBuf = parts[at + 1..].iter().collect();
            places.push(root.join(".disabled").join(rest));
        }
    }
    places
}

/// Where the file is now, on or off. More than one copy has no clear answer.
pub(super) fn physical(key: &Path) -> Result<Option<PathBuf>> {
    let mut found = None;
    for path in places(key) {
        if check_dir(path.parent().context(CHANGED)?)?
            && metadata(&path)?.is_some_and(|m| m.is_file())
        {
            ensure!(found.is_none(), TWICE);
            found = Some(path);
        }
    }
    Ok(found)
}

// ---- Changing files ----

struct Change {
    path: PathBuf,
    new: Option<Vec<u8>>,
}

#[derive(Serialize, Deserialize)]
struct Step {
    path: PathBuf,
    old: Option<String>,
    /// Checksum of the new content, or nothing when the file goes.
    new: Option<String>,
}

fn backup(base: &Path, path: &Path, bytes: &[u8]) -> Result<String> {
    let file = format!(
        "{}-{}",
        &sha256(path.to_string_lossy().as_bytes())[..16],
        &sha256(bytes)[..16]
    );
    let dir = base.join(install::BACKUPS);
    fs::create_dir_all(&dir).map_err(|_| anyhow::anyhow!(STORAGE))?;
    if !dir.join(&file).is_file() {
        settings::atomic_write(&dir.join(&file), bytes).map_err(|_| anyhow::anyhow!(STORAGE))?;
    }
    Ok(file)
}

fn read_backup(base: &Path, file: &str) -> Result<Vec<u8>> {
    ensure!(safe_name(file), STORAGE);
    let bytes =
        read_optional(&base.join(install::BACKUPS).join(file), MAX_FILE)?.context(STORAGE)?;
    ensure!(
        file.ends_with(&format!("-{}", &sha256(&bytes)[..16])),
        STORAGE
    );
    Ok(bytes)
}

fn write(path: &Path, bytes: Option<&[u8]>) -> Result<()> {
    match bytes {
        Some(bytes) => {
            create_dir(path.parent().context(WRITE)?)?;
            settings::atomic_write(path, bytes)
        }
        None => match fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        },
    }
}

/// Undo a change that was cut off, by a crash or a lost power supply. Files that someone
/// changed since then are left alone.
pub fn recover(base: &Path) -> Result<()> {
    let journal = base.join(JOURNAL);
    let Some(bytes) = read_optional(&journal, MAX_REGISTRY)? else {
        return Ok(());
    };
    let steps: Vec<Step> = serde_json::from_slice(&bytes).context(STORAGE)?;
    for step in steps.iter().rev() {
        let current = read_optional(&step.path, MAX_FILE)?.map(|b| sha256(&b));
        if current == step.new {
            let old = step
                .old
                .as_deref()
                .map(|file| read_backup(base, file))
                .transpose()?;
            write(&step.path, old.as_deref())?;
        }
    }
    fs::remove_file(journal)?;
    Ok(())
}

fn leaving(changes: &[Change]) -> Vec<PathBuf> {
    changes
        .iter()
        .filter(|c| c.new.is_none())
        .map(|c| c.path.clone())
        .collect()
}

/// Make every change or none. `commit` hears what was there before.
fn apply(
    base: &Path,
    changes: Vec<Change>,
    commit: impl FnOnce(&[Saved]) -> Result<()>,
) -> Result<()> {
    let mut steps = Vec::new();
    for change in &changes {
        let old = read_optional(&change.path, MAX_FILE)?;
        let old = old
            .map(|bytes| backup(base, &change.path, &bytes))
            .transpose()?;
        steps.push(Step {
            path: change.path.clone(),
            old,
            new: change.new.as_deref().map(sha256),
        });
    }
    settings::atomic_write(&base.join(JOURNAL), &serde_json::to_vec(&steps)?)
        .map_err(|_| anyhow::anyhow!(STORAGE))?;
    let result = changes
        .iter()
        .try_for_each(|change| {
            write(&change.path, change.new.as_deref()).map_err(|_| anyhow::anyhow!(WRITE))
        })
        .and_then(|()| {
            commit(
                &steps
                    .into_iter()
                    .map(|s| (s.path, s.old))
                    .collect::<Vec<_>>(),
            )
        });
    if let Err(error) = result {
        // The journal stays when this fails too, so the next start tries again.
        recover(base).with_context(|| format!("{error:#}"))?;
        return Err(error);
    }
    let _ = fs::remove_file(base.join(JOURNAL));
    Ok(())
}

/// Backups nobody can go back to only cost space.
fn tidy(base: &Path, old: impl IntoIterator<Item = Saved>) -> Result<()> {
    let mut used: BTreeSet<String> = install::backups_in_use(base)?;
    for package in load(base)?.into_values() {
        used.extend(package.replaced.into_values());
        used.extend(
            package
                .previous
                .into_iter()
                .flat_map(|p| p.saved)
                .filter_map(|(_, file)| file),
        );
    }
    for file in old
        .into_iter()
        .filter_map(|(_, file)| file)
        .filter(|f| safe_name(f) && !used.contains(f))
    {
        let _ = fs::remove_file(base.join(install::BACKUPS).join(file));
    }
    Ok(())
}

// ---- Getting a mod ready ----

pub(super) struct Prepared {
    id: String,
    package: Package,
    files: Vec<Placed>,
    left: Vec<String>,
    scanned: bool,
}

static PENDING: Mutex<Vec<(u64, Prepared)>> = Mutex::new(Vec::new());
static NEXT: AtomicU64 = AtomicU64::new(1);

/// What adding a mod would do, for the question before it.
#[derive(Debug, Serialize)]
pub struct Report {
    token: u64,
    id: String,
    name: String,
    version: String,
    from: String,
    files: Vec<ReportFile>,
    /// Programs and stand-in system files that stay out.
    left: Vec<String>,
    needs: Vec<Need>,
    /// Whether Microsoft Defender looked at it.
    scanned: bool,
    installed: bool,
}

#[derive(Debug, Serialize)]
struct ReportFile {
    name: String,
    size: u64,
    replaces: bool,
    /// Whether the player changed it since Cider added it.
    edited: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Need {
    id: String,
    name: String,
    /// Whether Cider can get it.
    ready: bool,
}

/// The words of a file name: `BetterDispatch-x64` is better, dispatch and x64.
fn words(file: &str) -> Vec<String> {
    let letters: Vec<char> = file.chars().collect();
    let mut words = vec![String::new()];
    for (at, letter) in letters.iter().enumerate() {
        let before = at.checked_sub(1).map(|i| letters[i]);
        let starts = letter.is_uppercase()
            && (before.is_some_and(|b| !b.is_uppercase())
                || letters.get(at + 1).is_some_and(|next| next.is_lowercase()));
        if !letter.is_alphanumeric() || starts {
            words.push(String::new());
        }
        if letter.is_alphanumeric()
            && let Some(word) = words.last_mut()
        {
            word.extend(letter.to_lowercase());
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

/// Judge a release file by its name: whether it can be opened, and which one suits Cider best.
fn score(file: &str) -> Option<i32> {
    let name = file.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    // These are also in the middle of ordinary words, such as Resource and Dispatch.
    let own = words(file);
    let says = |starts: &[&str]| own.iter().any(|w| starts.iter().any(|s| w.starts_with(s)));
    if !(archive::is_archive(&name) || place::loadable(&name))
        || has(&[
            "linux",
            "macos",
            "darwin",
            "android",
            "steamdeck",
            "-sdk",
            "_sdk",
            "-src",
            "-only.",
            "update-only",
        ])
        || says(&["source", "symbols", "developer"])
    {
        return None;
    }
    let mut score = if archive::is_archive(&name) { 12 } else { 10 };
    if has(&["vodka"]) {
        score += 20;
    } else if has(&["larp"]) {
        score += 8;
    } else if has(&[
        "victory", "darner", "foxhound", "suspect", "shadder", "tequila",
    ]) {
        score -= 8;
    }
    if says(&["patch", "hotfix", "update"]) {
        score -= 20;
    }
    if has(&["x64", "win64", "windows"]) {
        score += 3;
    }
    Some(score)
}

fn best(assets: &[releases::Asset]) -> Option<&releases::Asset> {
    assets
        .iter()
        .filter_map(|a| Some((score(&a.name)?, a)))
        .rev()
        .max_by_key(|(score, _)| *score)
        .map(|(_, a)| a)
}

/// Refuse a flagged download. True when Defender looked at it and found nothing.
pub(super) fn guarded(bytes: &[u8]) -> Result<bool> {
    match guard::scan(bytes) {
        guard::Answer::Threat(name) => bail!(
            "Windows Security found a threat in this download. Nothing was added. ({})",
            if name.is_empty() { "?" } else { &name }
        ),
        answer => Ok(answer == guard::Answer::Nothing),
    }
}

fn from_listing(listing: &catalog::Listing, repo: &str, version: &str) -> Result<Package> {
    let (home, from) = releases::page(repo)?;
    Ok(Package {
        name: listing.name.clone(),
        from,
        page: if listing.page.is_empty() {
            home
        } else {
            listing.page.clone()
        },
        repo: repo.to_owned(),
        version: version.to_owned(),
        needs: listing.needs.clone(),
        keys: listing.keys.clone(),
        ..Default::default()
    })
}

fn finish(id: String, mut package: Package, plan: place::Plan, scanned: bool) -> Prepared {
    for (need, wanted) in [(VISE, plan.vise), (HOOK, plan.hook)] {
        if wanted && id != need && !package.needs.iter().any(|n| n == need) {
            package.needs.push(need.into());
        }
    }
    Prepared {
        id,
        package,
        files: plan.files,
        left: plan.left,
        scanned,
    }
}

fn listed(
    listing: &catalog::Listing,
    direct: &catalog::Direct,
    bytes: Vec<u8>,
    name: &str,
    scanned: bool,
) -> Result<Prepared> {
    let plan = place::by_rules(
        archive::open(name, bytes)?,
        &direct.rules,
        &direct.keep,
        listing.id == VISE,
    )?;
    Ok(finish(
        listing.id.clone(),
        from_listing(listing, &direct.repo, &direct.version)?,
        plan,
        scanned,
    ))
}

/// Remember a mod that turned out to have nothing Cider can add, so its button says so.
fn prepare(base: &Path, id: &str, progress: &dyn Fn(u64, u64)) -> Result<Prepared> {
    let prepared = fetch(base, id, progress);
    if let Err(error) = &prepared
        && [releases::NO_FILE, place::NO_MOD, place::UNPLACED].contains(&&*error.to_string())
    {
        catalog::nothing_in(base, id);
    }
    prepared
}

fn fetch(base: &Path, id: &str, progress: &dyn Fn(u64, u64)) -> Result<Prepared> {
    let lists = catalog::cached(base);
    let listing = lists.find(id);
    let get = |repo: &str, asset: &releases::Asset| -> Result<(Vec<u8>, bool)> {
        progress(0, asset.size);
        let bytes = releases::download(repo, asset, &|done| progress(done, asset.size))?;
        let scanned = guarded(&bytes)?;
        Ok((bytes, scanned))
    };
    if let Some(listing) = listing
        && let Some(direct) = &listing.direct
    {
        let (bytes, scanned) = get(&direct.repo, &direct.asset)?;
        return listed(listing, direct, bytes, &direct.asset.name, scanned);
    }
    let known = load(base)?.remove(id);
    let repo = known
        .as_ref()
        .map(|p| p.repo.clone())
        .filter(|r| !r.is_empty())
        .or_else(|| listing.map(|l| l.repo.clone()));
    let repo = repo.filter(|r| !r.is_empty()).context(releases::NO_FILE)?;
    let release = releases::newest(&repo, |a| score(&a.name).is_some())?;
    let asset = best(&release.assets).context(CHANGED)?;
    let (bytes, scanned) = get(&repo, asset)?;
    let plan = place::by_shape(archive::open(&asset.name, bytes)?)?;
    let package = match (listing, known) {
        (Some(listing), _) => from_listing(listing, &repo, &release.tag)?,
        (None, Some(known)) => {
            let (page, from) = releases::page(&repo)?;
            Package {
                name: known.name,
                from,
                page,
                repo,
                version: release.tag,
                needs: Vec::new(),
                ..Default::default()
            }
        }
        (None, None) => bail!(CHANGED),
    };
    Ok(finish(id.to_owned(), package, plan, scanned))
}

/// `Rain (2).asi` is `Rain.asi`, numbered by the browser. It would load beside the first copy.
fn unnumbered(file: &str) -> String {
    let (stem, ext) = file
        .rsplit_once('.')
        .map_or((file, ""), |(s, _)| (s, &file[s.len()..]));
    let plain = stem
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once(" ("))
        .filter(|(s, n)| {
            !s.trim().is_empty() && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
        });
    plain.map_or_else(|| file.to_owned(), |(s, _)| format!("{s}{ext}"))
}

/// The folder in `packages` that a file belongs to.
fn package_folder(rel: &str) -> Option<&str> {
    let (top, rest) = rel.split_once('/')?;
    let (folder, _) = rest.split_once('/')?;
    top.eq_ignore_ascii_case("packages").then_some(folder)
}

/// What a mod added from a file is known by. The same mod in another download keeps its record.
fn identity(files: &[Placed], stem: &str, all: &Packages) -> String {
    if let Some(file) = files
        .iter()
        .find(|f| !f.rel.contains('/') && place::loadable(&f.rel))
    {
        return format!("file:{}", file.rel.to_lowercase());
    }
    let folder = files
        .iter()
        .filter(|f| f.root == Root::Exe)
        .filter_map(|f| package_folder(&f.rel))
        .min();
    let Some(folder) = folder else {
        return format!("file:{}", stem.to_lowercase());
    };
    // Older records have the name of the download instead.
    let manifest = Path::new("packages").join(folder).join(place::MANIFEST);
    all.iter()
        .find(|(id, package)| {
            id.starts_with("file:") && package.files.keys().any(|key| key.ends_with(&manifest))
        })
        .map_or_else(
            || format!("file:packages/{}", folder.to_lowercase()),
            |(id, _)| id.clone(),
        )
}

fn prepare_file(base: &Path, path: &Path) -> Result<Prepared> {
    let file = unnumbered(
        path.file_name()
            .and_then(|n| n.to_str())
            .context(place::NO_MOD)?,
    );
    ensure!(
        place::loadable(&file) || archive::is_archive(&file),
        place::NO_MOD
    );
    let bytes = read_optional(path, releases::MAX_DOWNLOAD)?
        .context("The file changed. Choose it again.")?;
    let scanned = guarded(&bytes)?;
    // A release file that a list knows brings its instructions, name and updates with it.
    if let Some((listing, direct)) = catalog::cached(base).exact(&sha256(&bytes)) {
        return listed(listing, direct, bytes, &direct.asset.name, scanned);
    }
    let plan = place::by_shape(archive::open(&file, bytes)?)?;
    let (from, page) = install::downloaded_from(path);
    let stem = file.rsplit_once('.').map_or(file.as_str(), |(s, _)| s);
    let id = identity(&plan.files, stem, &load(base)?);
    let package = Package {
        name: stem.replace('_', " "),
        from,
        page,
        ..Default::default()
    };
    Ok(finish(id, package, plan, scanned))
}

/// Whether a mod that others need is there, added by Cider or not.
fn present(id: &str, all: &Packages, list: &ModList, lists: &catalog::Catalog) -> bool {
    all.contains_key(id)
        || match id {
            VISE => list.vise.is_some(),
            HOOK => list
                .mods
                .iter()
                .any(|m| m.name.eq_ignore_ascii_case("vicehook.dll")),
            _ => managed(list)
                .values()
                .any(|key| lists.named(name(key)).is_some_and(|l| l.id == id)),
        }
}

fn unmet(needs: &[String], all: &Packages, list: &ModList, lists: &catalog::Catalog) -> Vec<Need> {
    needs
        .iter()
        .filter(|id| !present(id, all, list, lists))
        .map(|id| {
            let listing = lists.find(id);
            let name = listing.map_or_else(
                || {
                    if id == VISE {
                        "VISE".into()
                    } else {
                        id.clone()
                    }
                },
                |l| l.name.clone(),
            );
            Need {
                id: id.clone(),
                name,
                ready: listing.is_some_and(|l| l.ready),
            }
        })
        .collect()
}

fn describe(base: &Path, config: &Config, prepared: Prepared) -> Result<Report> {
    let dirs = Dirs::new(config)?;
    let all = load(base)?;
    let known = all.get(&prepared.id).map(|p| &p.files);
    let mut files = Vec::new();
    for file in &prepared.files {
        let key = dirs.key(file.root, &file.rel);
        let old = physical(&key)?
            .map(|path| read_optional(&path, MAX_FILE))
            .transpose()?
            .flatten();
        if old.as_deref() != Some(&file.bytes[..]) && !(old.is_some() && file.keep) {
            files.push(ReportFile {
                name: dirs.shown(&key),
                size: file.bytes.len() as u64,
                replaces: old.is_some(),
                edited: old.as_ref().is_some_and(|now| {
                    known
                        .and_then(|files| files.get(&key))
                        .is_some_and(|added| *added != sha256(now))
                }),
            });
        }
    }
    let token = NEXT.fetch_add(1, Ordering::Relaxed);
    let report = Report {
        token,
        id: prepared.id.clone(),
        name: prepared.package.name.clone(),
        version: prepared.package.version.clone(),
        from: prepared.package.from.clone(),
        files,
        left: prepared.left.clone(),
        needs: unmet(
            &prepared.package.needs,
            &all,
            &list(config),
            &catalog::cached(base),
        ),
        scanned: prepared.scanned,
        installed: all.contains_key(&prepared.id),
    };
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    // A mod, what it needs, and what that needs. Older ones were never answered.
    while pending.len() >= 6 {
        pending.remove(0);
    }
    pending.push((token, prepared));
    Ok(report)
}

// ---- Adding, removing and going back ----

fn install(base: &Path, config: &Config, prepared: Prepared) -> Result<()> {
    recover(base)?;
    let dirs = Dirs::new(config)?;
    let mut all = load(base)?;
    let before = all.get(&prepared.id).cloned();
    let id = &prepared.id;
    if id == VISE && before.is_none() {
        // Its own installer keeps a list of what it put there.
        ensure!(
            vise_root(config)?.is_none() && physical(&dirs.exe.join("xinput1_4.dll"))?.is_none(),
            "VISE is already installed. Update it the way you installed it."
        );
    }
    let known = before.as_ref().map(|p| p.files.clone()).unwrap_or_default();
    // New parts follow a mod that is off.
    let switches: Vec<_> = known
        .keys()
        .filter(|k| switched(&dirs, k))
        .filter_map(|k| Some((k, physical(k).ok()??)))
        .collect();
    let off = !switches.is_empty() && switches.iter().all(|(key, path)| *key != path);
    let mut package = prepared.package;
    package.replaced = before.as_ref().map(Package::originals).unwrap_or_default();
    let mut changes = Vec::new();
    // Files of the player that are about to be replaced.
    let mut own = Vec::new();
    for file in prepared.files {
        let key = dirs.key(file.root, &file.rel);
        let hash = sha256(&file.bytes);
        let current = physical(&key)?;
        let old = current
            .as_ref()
            .map(|path| read_optional(path, MAX_FILE))
            .transpose()?
            .flatten()
            .map(|b| sha256(&b));
        let shared = all
            .iter()
            .any(|(other, p)| other != id && p.files.contains_key(&key));
        ensure!(
            !shared || old.as_ref() == Some(&hash) || file.keep,
            "Another mod already brings this file: {}",
            dirs.shown(&key)
        );
        // Beside the program only a file this mod brought before is replaced.
        ensure!(
            file.root != Root::Exe
                || file.keep
                || old.is_none()
                || known.contains_key(&key)
                || dirs.package(&key).is_some(),
            place::UNPLACED
        );
        let theirs = old.is_some() && file.keep && old.as_ref() != known.get(&key);
        if old.as_ref() != Some(&hash) && !theirs {
            if old.is_some() && !known.contains_key(&key) {
                own.push(key.clone());
            }
            let path = current.unwrap_or_else(|| dirs.fresh(&key, off));
            changes.push(Change {
                path,
                new: Some(file.bytes),
            });
        }
        package.files.insert(key, hash);
    }
    // What the new version no longer brings goes, unless someone changed or shares it.
    for (key, hash) in known
        .iter()
        .filter(|(k, _)| !package.files.contains_key(*k))
    {
        let shared = all
            .iter()
            .any(|(other, p)| other != id && p.files.contains_key(key));
        if !shared
            && let Some(path) = physical(key)?
            && read_optional(&path, MAX_FILE)?.is_some_and(|b| sha256(&b) == *hash)
        {
            let new = package
                .replaced
                .get(key)
                .map(|file| read_backup(base, file))
                .transpose()?;
            changes.push(Change { path, new });
        }
    }
    package.added = now();
    let same_version = before
        .as_ref()
        .is_some_and(|b| b.version == package.version);
    if changes.is_empty() {
        package.previous = before.as_ref().and_then(|b| b.previous.clone());
    }
    let changed = !changes.is_empty();
    let gone = leaving(&changes);
    apply(base, changes, |saved| {
        for (key, old) in logical(saved, own.iter()) {
            if let Some(old) = old.filter(|_| own.contains(&key)) {
                package.replaced.insert(key, old);
            }
        }
        if changed && (before.is_some() || saved.iter().any(|(_, old)| old.is_some())) {
            package.previous = match &before {
                // A repair keeps the way back to the version before it.
                Some(b) if same_version && b.previous.is_some() => b.previous.clone(),
                _ => Some(Previous {
                    version: before
                        .as_ref()
                        .map(|b| b.version.clone())
                        .unwrap_or_default(),
                    files: known.clone(),
                    saved: logical(saved, package.files.keys().chain(known.keys())),
                }),
            };
        }
        let files: Vec<_> = package.files.keys().cloned().collect();
        all.insert(id.clone(), package);
        save(base, &all)?;
        install::forget(base, files.iter())
    })?;
    dirs.sweep(&gone);
    tidy(
        base,
        before
            .and_then(|b| b.previous)
            .map(|p| p.saved)
            .unwrap_or_default(),
    )
}

/// Record places as they are while the mod is on, so switching it does not lose them.
fn logical<'a>(saved: &[Saved], keys: impl Iterator<Item = &'a PathBuf>) -> Vec<Saved> {
    let keys: HashMap<_, _> = keys
        .flat_map(|key| places(key).into_iter().map(move |path| (path, key)))
        .collect();
    saved
        .iter()
        .map(|(path, old)| (keys.get(path).map_or(path, |key| *key).clone(), old.clone()))
        .collect()
}

/// Swap with the version before. Doing it twice changes nothing.
fn restore(base: &Path, config: &Config, id: &str) -> Result<()> {
    recover(base)?;
    let dirs = Dirs::new(config)?;
    let mut all = load(base)?;
    let before = all.get(id).cloned().context(CHANGED)?;
    let previous = before.previous.clone().context(CHANGED)?;
    let switches: Vec<_> = before
        .files
        .keys()
        .filter(|k| switched(&dirs, k))
        .filter_map(|k| Some((k, physical(k).ok()??)))
        .collect();
    let off = !switches.is_empty() && switches.iter().all(|(key, path)| *key != path);
    let mut changes = Vec::new();
    for (key, old) in &previous.saved {
        let new = old
            .as_deref()
            .map(|file| read_backup(base, file))
            .transpose()?;
        let path = physical(key)?.unwrap_or_else(|| dirs.fresh(key, off));
        changes.push(Change { path, new });
    }
    let gone = leaving(&changes);
    apply(base, changes, |saved| {
        let mut package = before.clone();
        package.replaced = before.originals();
        package.previous = Some(Previous {
            version: before.version.clone(),
            files: before.files.clone(),
            saved: logical(saved, previous.saved.iter().map(|(key, _)| key)),
        });
        package.version = previous.version.clone();
        package.files = previous.files.clone();
        if package.files.is_empty() {
            // The old files were there before Cider managed them.
            package.files = previous
                .saved
                .iter()
                .filter_map(|(key, old)| {
                    let bytes = read_backup(base, old.as_deref()?).ok()?;
                    Some((key.clone(), sha256(&bytes)))
                })
                .collect();
        }
        all.insert(id.to_owned(), package);
        save(base, &all)
    })?;
    dirs.sweep(&gone);
    Ok(())
}

#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct Removed {
    /// Files someone changed, which stay.
    kept: usize,
    /// Files that were there before the mod and are back.
    returned: usize,
}

/// Take away what Cider added and give back what it replaced. Files someone changed stay.
fn remove(base: &Path, config: &Config, id: &str) -> Result<Removed> {
    recover(base)?;
    let dirs = Dirs::new(config)?;
    let mut all = load(base)?;
    let package = all.remove(id).context(CHANGED)?;
    let mut changes = Vec::new();
    let mut removed = Removed::default();
    let originals = package.originals();
    let mut spared = BTreeSet::new();
    for (key, hash) in &package.files {
        let original = originals.get(key);
        if let Some(other) = all.values_mut().find(|p| p.files.contains_key(key)) {
            // The last mod with this file gives it back.
            if let Some(file) = original {
                other.replaced.entry(key.clone()).or_insert(file.clone());
            }
            continue;
        }
        let new = original.and_then(|file| {
            let bytes = read_backup(base, file).ok();
            if bytes.is_none() {
                spared.insert(file.clone());
            }
            bytes
        });
        let Some(path) = physical(key)? else {
            if new.is_some() {
                removed.returned += 1;
                changes.push(Change {
                    path: key.clone(),
                    new,
                });
            }
            continue;
        };
        if read_optional(&path, MAX_FILE)?.is_some_and(|b| sha256(&b) == *hash) {
            removed.returned += usize::from(new.is_some());
            changes.push(Change { path, new });
        } else {
            // A copy from before the mod stays in the backup folder too.
            spared.extend(original.cloned());
            removed.kept += 1;
        }
    }
    let gone = leaving(&changes);
    let mut copies = Vec::new();
    apply(base, changes, |saved| {
        copies = saved.to_vec();
        save(base, &all)
    })?;
    // It can be downloaded again, so nothing of it is kept.
    tidy(
        base,
        copies
            .into_iter()
            .chain(package.previous.into_iter().flat_map(|p| p.saved))
            .chain(package.replaced.into_iter().map(|(key, file)| (key, Some(file))))
            .filter(|(_, file)| file.as_ref().is_none_or(|f| !spared.contains(f))),
    )?;
    dirs.sweep(&gone);
    Ok(removed)
}

pub(super) fn switch(
    config: &Config,
    keys: impl IntoIterator<Item = PathBuf>,
    on: &dyn Fn(&Path) -> bool,
) -> Result<()> {
    let dirs = Dirs::new(config)?;
    let mut moves = Vec::new();
    for key in keys {
        // A file that is gone has nothing to switch.
        let Some(path) = physical(&key)? else {
            continue;
        };
        let target = if on(&key) {
            key.clone()
        } else {
            parked(&dirs, &key)
        };
        if (path == key) == on(&key) {
            continue;
        }
        if dirs.package(&key).is_some() {
            // The whole folder, with what the mod or the player put there since.
            let (from, to) = path.parent().zip(target.parent()).context(CHANGED)?;
            moves.push((from.to_owned(), to.to_owned()));
        } else {
            moves.push((path, target));
        }
    }
    profiles::apply(&moves, || Ok(()))
}

fn toggle(base: &Path, config: &Config, id: &str, enabled: bool) -> Result<()> {
    let dirs = Dirs::new(config)?;
    let package = load(base)?.remove(id).context(CHANGED)?;
    if id == VISE {
        // The rest of it does nothing without its loader.
        return super::set_vise_enabled(config, enabled);
    }
    switch(
        config,
        package.files.into_keys().filter(|k| switched(&dirs, k)),
        &|_| enabled,
    )
}

// ---- Files that were added by hand ----

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Known {
    id: String,
    name: String,
    /// Stated only when the checksum matches a release.
    version: String,
}

fn recognise(lists: &catalog::Catalog, key: &Path, path: &Path) -> Option<Known> {
    let listing = lists.named(name(key));
    // Reading every file on each visit would be slow, so only those with a known name are.
    let exact = listing
        .and_then(|_| read_optional(path, 64 * 1024 * 1024).ok()?)
        .map(|b| sha256(&b));
    let exact = exact.as_deref().and_then(|hash| lists.exact(hash));
    match (exact, listing) {
        (Some((listing, direct)), _) => Some(Known {
            id: listing.id.clone(),
            name: listing.name.clone(),
            version: direct.version.clone(),
        }),
        (None, Some(listing)) => Some(Known {
            id: listing.id.clone(),
            name: listing.name.clone(),
            version: String::new(),
        }),
        _ => None,
    }
}

/// Look after a file the player added, on their word that it is this mod.
fn adopt(base: &Path, config: &Config, path: &Path) -> Result<()> {
    recover(base)?;
    let lists = catalog::cached(base);
    let key = managed(&list(config)).remove(path).context(CHANGED)?;
    let known = recognise(&lists, &key, path).context(CHANGED)?;
    let listing = lists.find(&known.id).context(CHANGED)?;
    let mut all = load(base)?;
    ensure!(
        !all.contains_key(&known.id) && !all.values().any(|p| p.files.contains_key(&key)),
        CHANGED
    );
    let mut package = from_listing(listing, &listing.repo, &known.version)?;
    // Where the file came from is not known, only what it is.
    package.from = install::downloaded_from(path).0;
    let dirs = Dirs::new(config)?;
    for (other, path) in managed(&list(config))
        .into_iter()
        .map(|(path, key)| (key, path))
    {
        let ours = other == key
            || (switched(&dirs, &other)
                && lists.named(name(&other)).is_some_and(|l| l.id == known.id));
        if ours && !all.values().any(|p| p.files.contains_key(&other)) {
            package.files.insert(
                other,
                sha256(&read_optional(&path, MAX_FILE)?.context(CHANGED)?),
            );
        }
    }
    install::forget(base, package.files.keys())?;
    all.insert(known.id, package);
    save(base, &all)
}

fn link(base: &Path, id: &str, repo: &str, version: &str) -> Result<()> {
    let mut all = load(base)?;
    let package = all.get_mut(id).context(CHANGED)?;
    let version = version.trim();
    ensure!(
        version.len() <= 255 && !version.chars().any(char::is_control),
        "Invalid installed version."
    );
    package.repo = if repo.is_empty() {
        String::new()
    } else {
        releases::normalize_repo(repo)?
    };
    package.version = version.to_owned();
    save(base, &all)
}

// ---- What the page shows ----

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    id: String,
    name: String,
    from: String,
    page: bool,
    repo: String,
    version: String,
    added: u64,
    previous: Option<String>,
    image: Option<String>,
    /// Paths of the files with a switch, as the mod list has them.
    files: Vec<PathBuf>,
    /// Everything it brought, as a person would write it.
    parts: Vec<String>,
    needs: Vec<Need>,
    used_by: Vec<String>,
    listed: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Clash {
    key: String,
    mods: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct Extras {
    packages: Vec<View>,
    known: HashMap<PathBuf, Known>,
    clashes: Vec<Clash>,
    pub(super) hunt: Option<super::hunt::View>,
}

/// The keys Cider itself listens to in the game. F11 is left out: a mod gets it too, except
/// while a performance alert shows.
fn own_keys(config: &Config) -> Vec<String> {
    let data = &config.paths.data_dir;
    let chosen = if data.is_absolute() {
        settings::load(data).unwrap_or_default()
    } else {
        settings::Values::default()
    };
    let fixed = ["F5", "F6", "F8"].map(str::to_owned);
    let choices = [
        ("menu_key", "F10"),
        ("panel_key", "F9"),
        ("first_person_key", "F7"),
    ];
    choices
        .iter()
        .filter_map(|(setting, usual)| {
            let key = chosen
                .get(*setting)
                .filter(|key| *key != settings::DEFAULT)
                .map_or(*usual, String::as_str);
            keys::known(key)
        })
        .chain(fixed)
        .collect()
}

fn stated(paths: impl Iterator<Item = PathBuf>) -> Vec<String> {
    let mut found = Vec::new();
    for path in paths.filter(|p| place::is_config(name(p))) {
        if let Ok(Some(bytes)) = read_optional(&path, keys::MAX_SETTINGS) {
            found.extend(keys::read(&String::from_utf8_lossy(&bytes)));
        }
    }
    found
}

fn clashes(users: Vec<(String, Vec<String>)>) -> Vec<Clash> {
    let mut by_key: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (mod_name, keys) in users {
        for key in keys {
            let mods = by_key.entry(key).or_default();
            if !mods.contains(&mod_name) {
                mods.push(mod_name.clone());
            }
        }
    }
    by_key
        .into_iter()
        .filter(|(_, mods)| mods.len() > 1)
        .map(|(key, mods)| Clash { key, mods })
        .collect()
}

/// Everything about packages for a list that was just read.
pub(super) fn extras(base: &Path, config: &Config, list: &ModList) -> Result<Extras> {
    let all = load(base)?;
    let hunt = super::hunt::view(base)?;
    let Ok(dirs) = Dirs::new(config) else {
        return Ok(Extras {
            hunt,
            ..Default::default()
        });
    };
    let lists = catalog::cached(base);
    let places = managed(list);
    let switches = switchable(list);
    let mut users = vec![("Cider".to_owned(), own_keys(config))];
    let mut packages = Vec::new();
    for (id, package) in &all {
        let files: Vec<_> = switches
            .iter()
            .filter(|(_, key)| package.files.contains_key(*key))
            .collect();
        let on = files.iter().any(|(path, key)| path == key);
        if on || (id == VISE && list.vise.as_ref().is_some_and(|v| v.enabled)) {
            let mut keys = stated(package.files.keys().cloned());
            if keys.is_empty() {
                keys = package.keys.iter().filter_map(|k| keys::known(k)).collect();
            }
            users.push((package.name.clone(), keys));
        }
        let listing = lists.find(id);
        packages.push(View {
            id: id.clone(),
            name: package.name.clone(),
            from: package.from.clone(),
            page: !package.page.is_empty(),
            repo: package.repo.clone(),
            version: package.version.clone(),
            added: package.added,
            previous: package.previous.as_ref().map(|p| p.version.clone()),
            image: listing.and_then(|l| l.images.first().cloned()),
            files: files.into_iter().map(|(path, _)| path.clone()).collect(),
            parts: package.files.keys().map(|k| dirs.shown(k)).collect(),
            needs: unmet(&package.needs, &all, list, &lists),
            used_by: all
                .values()
                .filter(|p| p.needs.contains(id))
                .map(|p| p.name.clone())
                .collect(),
            listed: listing.is_some(),
        });
    }
    let mut known = HashMap::new();
    for (path, key) in &places {
        if all.values().any(|p| p.files.contains_key(key)) {
            continue;
        }
        let hit = recognise(&lists, key, path).filter(|hit| !all.contains_key(&hit.id));
        if path == key {
            let title = hit
                .as_ref()
                .map_or_else(|| name(key).to_owned(), |h| h.name.clone());
            let beside = ["ini", "json", "toml"].map(|ext| key.with_extension(ext));
            let mut keys = stated(beside.into_iter());
            if keys.is_empty()
                && let Some(listing) = hit.as_ref().and_then(|h| lists.find(&h.id))
            {
                keys = listing.keys.iter().filter_map(|k| keys::known(k)).collect();
            }
            users.push((title, keys));
        }
        // Mods linked to a repository already have a way to update.
        if let Some(hit) = hit.filter(|_| list.updates.get(path).is_none_or(Option::is_none)) {
            known.insert(path.clone(), hit);
        }
    }
    Ok(Extras {
        packages,
        known,
        clashes: clashes(users),
        hunt,
    })
}

fn check(base: &Path, id: &str) -> Result<updates::Latest> {
    let package = load(base)?.remove(id).context(CHANGED)?;
    let lists = catalog::cached(base);
    let tag = match lists.find(id).filter(|l| !l.version.is_empty() && l.ready) {
        Some(listing) => listing.version.clone(),
        None => {
            ensure!(!package.repo.is_empty(), CHANGED);
            releases::newest(&package.repo, |a| score(&a.name).is_some())?.tag
        }
    };
    let available = if package.version == tag
        || package.version.strip_prefix('v') == Some(&tag)
        || tag.strip_prefix('v') == Some(&package.version)
    {
        Some(false)
    } else {
        updater::compare_versions(&package.version, &tag).map(|ordering| ordering.is_lt())
    };
    Ok(updates::Latest { tag, available })
}

// ---- Commands ----

async fn blocking<T: Send + 'static>(run: impl FnOnce() -> Reply<T> + Send + 'static) -> Reply<T> {
    async_runtime::spawn_blocking(run)
        .await
        .map_err(|e| e.to_string())?
}

/// Run a change to the mod folders under the lock that Play uses too.
async fn change<T: Send + 'static>(
    state: State<'_, Launcher>,
    run: impl FnOnce(&Path) -> Result<T> + Send + 'static,
) -> Reply<T> {
    let state = state.inner().clone();
    blocking(move || {
        change_mod(&state, || {
            platform::ready(&state.base)?;
            run(&state.base)
        })
    })
    .await
}

#[derive(Serialize)]
pub struct Lists {
    mods: Vec<catalog::Listing>,
    sites: Vec<catalog::Site>,
}

/// `ask` false shows the kept lists at once. `fresh` asks the sites again early.
#[tauri::command]
pub async fn mod_catalog(state: State<'_, Launcher>, ask: bool, fresh: bool) -> Reply<Lists> {
    let base = state.base.clone();
    blocking(move || {
        let catalog = if ask {
            reply(catalog::update(&base, fresh))?
        } else {
            catalog::cached(&base)
        };
        Ok(Lists {
            mods: catalog.mods.clone(),
            sites: catalog.sites.clone(),
        })
    })
    .await
}

#[tauri::command]
pub async fn mod_text(state: State<'_, Launcher>, id: String) -> Reply<catalog::Text> {
    let base = state.base.clone();
    blocking(move || {
        let text = catalog::text(catalog::cached(&base).find(&id).ok_or(CHANGED)?, |a| {
            score(&a.name).is_some()
        });
        if text.nothing {
            catalog::nothing_in(&base, &id);
        }
        Ok(text)
    })
    .await
}

#[derive(Clone, Serialize)]
struct Progress {
    id: String,
    done: u64,
    size: u64,
}

/// Download and check a mod. Nothing in the mod folders changes yet.
#[tauri::command]
pub async fn prepare_mod(
    app: AppHandle,
    state: State<'_, Launcher>,
    config: Config,
    id: String,
) -> Reply<Report> {
    let base = state.base.clone();
    blocking(move || {
        let progress = |done, size| {
            let _ = app.emit(
                "mod-progress",
                Progress {
                    id: id.clone(),
                    done,
                    size,
                },
            );
        };
        reply(
            prepare(&base, &id, &progress).and_then(|prepared| describe(&base, &config, prepared)),
        )
    })
    .await
}

#[tauri::command]
pub async fn inspect_mod_file(
    state: State<'_, Launcher>,
    config: Config,
    path: PathBuf,
) -> Reply<Report> {
    let base = state.base.clone();
    blocking(move || {
        reply(prepare_file(&base, &path).and_then(|prepared| describe(&base, &config, prepared)))
    })
    .await
}

#[tauri::command]
pub async fn install_mod(state: State<'_, Launcher>, config: Config, token: u64) -> Reply<()> {
    change(state, move |base| {
        let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
        let at = pending
            .iter()
            .position(|(t, _)| *t == token)
            .context("The file changed. Choose it again.")?;
        let (_, prepared) = pending.remove(at);
        drop(pending);
        install(base, &config, prepared)
    })
    .await
}

#[tauri::command]
pub fn cancel_mod(token: u64) {
    PENDING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|(t, _)| *t != token);
}

#[tauri::command]
pub async fn remove_mod(state: State<'_, Launcher>, config: Config, id: String) -> Reply<Removed> {
    change(state, move |base| remove(base, &config, &id)).await
}

#[tauri::command]
pub async fn restore_package(state: State<'_, Launcher>, config: Config, id: String) -> Reply<()> {
    change(state, move |base| restore(base, &config, &id)).await
}

#[tauri::command]
pub async fn toggle_package(
    state: State<'_, Launcher>,
    config: Config,
    id: String,
    enabled: bool,
) -> Reply<()> {
    change(state, move |base| toggle(base, &config, &id, enabled)).await
}

#[tauri::command]
pub async fn adopt_mod(state: State<'_, Launcher>, config: Config, path: PathBuf) -> Reply<()> {
    change(state, move |base| adopt(base, &config, &path)).await
}

#[tauri::command]
pub async fn link_package(
    state: State<'_, Launcher>,
    id: String,
    repo: Option<String>,
    version: String,
) -> Reply<()> {
    change(state, move |base| {
        link(base, &id, repo.as_deref().unwrap_or_default(), &version)
    })
    .await
}

#[tauri::command]
pub async fn check_package(state: State<'_, Launcher>, id: String) -> Reply<updates::Latest> {
    let base = state.base.clone();
    blocking(move || reply(check(&base, &id))).await
}

/// Open the page of a listed or installed mod. The page itself never names an address.
#[tauri::command]
pub fn open_listing(state: State<'_, Launcher>, id: String, repository: bool) -> Reply<()> {
    reply((|| {
        let package = load(&state.base)?.remove(&id);
        let lists = catalog::cached(&state.base);
        let (page, repo) = match (lists.find(&id), &package) {
            (Some(listing), _) => (listing.page.clone(), listing.repo.clone()),
            (None, Some(package)) => (package.page.clone(), package.repo.clone()),
            _ => bail!(CHANGED),
        };
        let page = if repository && !repo.is_empty() {
            releases::page(&repo)?.0
        } else {
            page
        };
        let url = reqwest::Url::parse(&page)
            .ok()
            .filter(|u| u.scheme() == "https")
            .context(CHANGED)?;
        platform::open(url.as_str().as_ref())
    })())
}

#[cfg(test)]
pub(super) mod tests;
