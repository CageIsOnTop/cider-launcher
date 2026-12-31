//! Mods that can be searched: aVIary's reviewed list, PortWatch's public catalogue and
//! repositories tagged on GitHub. Only those lists are read, at most every few hours, and
//! kept so that searching works offline. The sites and rules come from Palm by
//! signup098ezxs (MIT, see third-party/palm).
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{Arc, LazyLock, Mutex},
};

use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::{
    install::now,
    place::{Rule, loadable},
    read_optional,
    updates::releases,
};
use crate::{settings, updater};

const FOLDER: &str = "mod-lists";
const MAX_LIST: u64 = 64 * 1024 * 1024;
/// Asking again sooner than this cannot bring anything new.
const AT_LEAST: u64 = 300;
const AVIARY: &str =
    "https://raw.githubusercontent.com/CrumbleCode/aVIary-registry/published/index.json";
/// aVIary signs its list. The key is the one in its own app and in the job that publishes the list.
const AVIARY_KEY: &str = "KKw72u6HhVBbzhwQ3R2Joe+0QqtFpDpha4jct1qmIPM=";
const PORTWATCH: &str = "https://portwatch-vi.xyz/data/mods.json";
const SEARCH: &str = "https://api.github.com/search/repositories?per_page=100&sort=stars&q=";
const TOPICS: [&str; 3] = ["topic:gta6-mods", "topic:vicehook", "topic:vise+gta"];
/// Hosts the content security policy lets the page load pictures from.
const PICTURES: [&str; 4] = [
    "raw.githubusercontent.com",
    "github.com",
    "codeberg.org",
    "codefloe.com",
];

/// A file with instructions where its parts go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Direct {
    pub version: String,
    /// `owner/repo` on GitHub.
    pub repo: String,
    pub asset: releases::Asset,
    pub rules: Vec<Rule>,
    pub keep: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct Tested {
    pub yes: u32,
    pub all: u32,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub id: String,
    pub name: String,
    pub author: String,
    pub about: String,
    pub kind: &'static str,
    /// The site that lists it: aviary, portwatch or github.
    pub site: &'static str,
    /// Every site that lists it, the one above first.
    pub sites: Vec<&'static str>,
    pub page: String,
    /// Empty when its releases cannot be read.
    pub repo: String,
    pub version: String,
    pub updated: String,
    pub listed: String,
    pub stars: u32,
    pub downloads: u32,
    pub images: Vec<String>,
    pub needs: Vec<String>,
    pub keys: Vec<String>,
    pub tested: Tested,
    /// Whether Cider can add it. Otherwise its page says how.
    pub ready: bool,
    /// Download size, when the list states it.
    pub size: u64,
    #[serde(skip)]
    pub(super) direct: Option<Direct>,
    #[serde(skip)]
    pub text: Text,
}

/// The longer texts of one mod, sent only when its page opens. Markdown.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Text {
    pub about: String,
    pub usage: String,
    pub changes: String,
    /// Looking at its releases showed that Cider has nothing to add.
    pub nothing: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Site {
    pub id: &'static str,
    pub count: usize,
    /// Seconds since 1970, or 0 when it was never read.
    pub at: u64,
    pub error: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct Catalog {
    pub mods: Vec<Listing>,
    pub sites: Vec<Site>,
    /// Lower-case names of the files that load, to the mods that bring them.
    names: HashMap<String, Vec<usize>>,
    /// Checksums of release files, to the mod and that version.
    hashes: HashMap<String, (usize, Direct)>,
}

impl Catalog {
    pub fn find(&self, id: &str) -> Option<&Listing> {
        self.mods.iter().find(|m| m.id == id)
    }
    /// The mod and version a file is, by its checksum.
    pub fn exact(&self, sha256: &str) -> Option<(&Listing, &Direct)> {
        self.hashes
            .get(&sha256.to_ascii_lowercase())
            .map(|(i, d)| (&self.mods[*i], d))
    }
    /// The only mod that brings a file of this name. A name is no proof.
    pub fn named(&self, file: &str) -> Option<&Listing> {
        match self.names.get(&file.to_lowercase())?.as_slice() {
            [one] => Some(&self.mods[*one]),
            _ => None,
        }
    }
}

// ---- aVIary ----

#[derive(Deserialize)]
struct Index {
    mods: Vec<Entry>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct English {
    en: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Entry {
    id: String,
    name: String,
    author: String,
    homepage: String,
    kind: String,
    category: Vec<String>,
    summary: English,
    description: English,
    how_to_use: English,
    images: Vec<String>,
    claims: Claims,
    requires: Vec<Need>,
    versions: Vec<Version>,
    downloads: u32,
    stars: u32,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Claims {
    hotkeys: Vec<String>,
}

#[derive(Deserialize)]
struct Need {
    id: String,
}

#[derive(Deserialize)]
struct Version {
    version: String,
    #[serde(default)]
    released: String,
    asset: File,
    #[serde(default)]
    install: Vec<Rule>,
    #[serde(default)]
    keep_on_update: Vec<String>,
    #[serde(default)]
    changelog: English,
    available: Option<bool>,
    /// Steps beyond copying files, which Cider does not take.
    installer: Option<serde::de::IgnoredAny>,
    ini: Option<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
struct File {
    url: String,
    sha256: String,
    size: u64,
}

impl Version {
    fn direct(&self) -> Option<Direct> {
        let rest = self.asset.url.strip_prefix("https://github.com/")?;
        let parts: Vec<_> = rest.split('/').collect();
        let [owner, name, "releases", "download", _, file] = parts[..] else {
            return None;
        };
        let sound =
            self.sha256().len() == 64 && self.sha256().bytes().all(|b| b.is_ascii_hexdigit());
        if self.install.is_empty()
            || self.asset.size > releases::MAX_DOWNLOAD
            || self.installer.is_some()
            || self.ini.is_some()
            || self.available == Some(false)
            || !sound
        {
            return None;
        }
        Some(Direct {
            version: self.version.clone(),
            repo: releases::normalize_repo(&format!("{owner}/{name}")).ok()?,
            asset: releases::Asset::new(
                &file.replace("%20", " "),
                self.asset.size,
                &self.asset.url,
                self.sha256(),
            ),
            rules: self.install.clone(),
            keep: self.keep_on_update.clone(),
        })
    }
    fn sha256(&self) -> &str {
        &self.asset.sha256
    }
}

/// The list keeps versions in no fixed order.
fn newest(versions: &[Version]) -> Option<&Version> {
    versions
        .iter()
        .filter(|v| v.available != Some(false))
        .max_by(|a, b| {
            updater::compare_versions(&a.version, &b.version)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.released.cmp(&b.released))
        })
}

fn pictures(all: Vec<String>) -> Vec<String> {
    all.into_iter()
        .filter(|url| {
            reqwest::Url::parse(url).is_ok_and(|u| {
                u.scheme() == "https" && u.host_str().is_some_and(|h| PICTURES.contains(&h))
            })
        })
        .take(8)
        .collect()
}

fn short(text: &str, limit: usize) -> String {
    let text = text.trim();
    match text.char_indices().nth(limit) {
        Some((at, _)) => format!("{}…", text[..at].trim_end()),
        None => text.to_owned(),
    }
}

fn aviary(catalog: &mut Catalog, bytes: &[u8]) -> Result<()> {
    let index: Index = serde_json::from_slice(bytes)?;
    for entry in index.mods {
        let sound = !entry.id.is_empty()
            && entry
                .id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c));
        let Some(latest) = newest(&entry.versions).filter(|_| sound && !entry.name.is_empty())
        else {
            continue;
        };
        if unpaid(&entry.name, &entry.summary.en) {
            continue;
        }
        let kind = match () {
            () if entry.kind == "framework" => "loaders",
            () => [
                ("coop", "multiplayer"),
                ("multiplayer", "multiplayer"),
                ("menus", "menus"),
                ("trainers", "menus"),
                ("vehicles", "vehicles"),
                ("music", "audio"),
                ("characters", "characters"),
                ("camera", "graphics"),
                ("weapons", "gameplay"),
                ("gameplay", "gameplay"),
                ("tools", "tools"),
            ]
            .iter()
            .find(|(name, _)| entry.category.iter().any(|c| c == name))
            .map_or("gameplay", |(_, kind)| kind),
        };
        let direct = latest.direct();
        let home = releases::normalize_repo(&entry.homepage).ok();
        let at = catalog.mods.len();
        for version in &entry.versions {
            let Some(direct) = version.direct() else {
                continue;
            };
            for rule in direct
                .rules
                .iter()
                .filter(|r| !r.from.contains('*') && loadable(&r.from))
            {
                let name = if rule.to.ends_with('/') {
                    &rule.from
                } else {
                    &rule.to
                };
                let owners = catalog
                    .names
                    .entry(name.rsplit('/').next().unwrap_or(name).to_lowercase())
                    .or_default();
                if !owners.contains(&at) {
                    owners.push(at);
                }
            }
            catalog
                .hashes
                .entry(version.sha256().to_ascii_lowercase())
                .or_insert((at, direct));
        }
        catalog.mods.push(Listing {
            page: format!("https://aviary.at/mods/{}/", entry.id),
            site: "aviary",
            sites: vec!["aviary"],
            kind,
            repo: direct
                .as_ref()
                .map(|d| d.repo.clone())
                .or(home)
                .unwrap_or_default(),
            version: latest.version.clone(),
            updated: latest.released.clone(),
            listed: entry
                .versions
                .iter()
                .map(|v| v.released.as_str())
                .min()
                .unwrap_or_default()
                .to_owned(),
            stars: entry.stars,
            downloads: entry.downloads,
            images: pictures(entry.images),
            needs: entry
                .requires
                .into_iter()
                .map(|r| r.id)
                .filter(|id| *id != entry.id)
                .collect(),
            keys: entry.claims.hotkeys,
            ready: direct.is_some(),
            size: latest.asset.size,
            text: Text {
                about: short(&entry.description.en, 12_000),
                usage: short(&entry.how_to_use.en, 4_000),
                changes: short(&latest.changelog.en, 12_000),
                nothing: false,
            },
            direct,
            about: short(&entry.summary.en, 300),
            id: entry.id,
            name: short(&entry.name, 80),
            author: short(&entry.author, 60),
            tested: Tested::default(),
        });
    }
    ensure!(!catalog.mods.is_empty(), MALFORMED);
    Ok(())
}

// ---- PortWatch ----

#[derive(Deserialize)]
struct Watch {
    mods: Vec<Watched>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Watched {
    id: String,
    name: String,
    repo: String,
    forge: Option<String>,
    category: String,
    listed_at: Option<String>,
    works: Vec<Works>,
    hidden: Option<serde_json::Value>,
    gh: Option<About>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Works {
    yes: u32,
    n: u32,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct About {
    description: Option<String>,
    lead: Option<String>,
    image: Option<String>,
    stars: Option<u32>,
    pushed_at: Option<String>,
    archived: bool,
    release: Option<Tag>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Tag {
    tag: Option<String>,
    at: Option<String>,
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Mods that share a repository cannot be told apart by it.
fn same_repo<'a>(catalog: &'a mut Catalog, repo: &str) -> Vec<&'a mut Listing> {
    catalog
        .mods
        .iter_mut()
        .filter(|m| !repo.is_empty() && m.repo.eq_ignore_ascii_case(repo))
        .collect()
}

/// Note another site that lists these mods, so choosing that site finds them too.
fn also(known: &mut [&mut Listing], site: &'static str) {
    for listing in known {
        if !listing.sites.contains(&site) {
            listing.sites.push(site);
        }
    }
}

fn portwatch(catalog: &mut Catalog, bytes: &[u8]) -> Result<()> {
    let file: Watch = serde_json::from_slice(bytes)?;
    ensure!(!file.mods.is_empty(), MALFORMED);
    for entry in file.mods {
        let host = match entry.forge.as_deref() {
            None | Some("github") => "github.com",
            Some("codeberg") => "codeberg.org",
            // Known hosts whose releases Cider does not read.
            Some("gitlab") => "gitlab.com",
            Some("codefloe") => "codefloe.com",
            _ => continue,
        };
        let sound = !entry.id.is_empty()
            && entry
                .id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c));
        if entry.hidden.is_some() || !sound || entry.name.is_empty() || !entry.repo.contains('/') {
            continue;
        }
        let address = format!("https://{host}/{}", entry.repo);
        let repo = releases::normalize_repo(&address).unwrap_or_default();
        let tested = Tested {
            yes: entry.works.iter().map(|w| w.yes).sum(),
            all: entry.works.iter().map(|w| w.n).sum(),
        };
        let about = entry.gh.unwrap_or_default();
        let mut known = same_repo(catalog, &repo);
        if !known.is_empty() {
            also(&mut known, "portwatch");
            // Results are for the repository, so they fit only a mod that has it alone.
            if let [one] = known.as_mut_slice() {
                one.tested = tested;
                if one.images.is_empty() {
                    one.images = pictures(about.image.into_iter().collect());
                }
            }
            continue;
        }
        let release = about.release.unwrap_or_default();
        let text = [about.description, about.lead]
            .into_iter()
            .flatten()
            .find(|t| !t.trim().is_empty())
            .unwrap_or_default();
        let listing = Listing {
            id: format!("{host}:{}", entry.repo.to_lowercase()),
            name: short(&unescape(&entry.name), 80),
            author: short(entry.repo.split('/').next().unwrap_or_default(), 60),
            about: short(&unescape(&text), 300),
            kind: match entry.category.as_str() {
                "menus" => "menus",
                "hooks" => "loaders",
                "fixes" => "fixes",
                "multiplayer" => "multiplayer",
                "graphics" => "graphics",
                "launchers" => continue,
                _ => "",
            },
            site: "portwatch",
            sites: vec!["portwatch"],
            page: format!("https://portwatch-vi.xyz/mods/#{}", entry.id),
            ready: !repo.is_empty() && release.tag.is_some(),
            repo,
            version: release.tag.unwrap_or_default(),
            updated: release.at.or(about.pushed_at).unwrap_or_default(),
            listed: entry.listed_at.unwrap_or_default(),
            stars: about.stars.unwrap_or(0),
            images: pictures(about.image.into_iter().collect()),
            tested,
            ..Default::default()
        };
        if !about.archived || listing.ready {
            offer(catalog, listing);
        }
    }
    Ok(())
}

// ---- GitHub ----

#[derive(Serialize, Deserialize)]
struct Found {
    items: Vec<Repo>,
}

#[derive(Serialize, Deserialize)]
struct Repo {
    full_name: String,
    name: String,
    description: Option<String>,
    stargazers_count: u32,
    pushed_at: Option<String>,
    created_at: Option<String>,
    archived: bool,
    #[serde(default)]
    topics: Vec<String>,
}

static GAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:\b|_)(?:gta|grand theft auto)[\s_-]*(?:vi|6)(?:\b|[_-])").unwrap()
});

/// `mod-night-sky` as a person would write it.
fn title(repo: &str) -> String {
    let name = repo.replace(['-', '_'], " ");
    let name = name.strip_prefix("mod ").unwrap_or(&name).trim();
    let mut letters = name.chars();
    short(
        &letters
            .next()
            .map(|c| c.to_uppercase().collect::<String>() + letters.as_str())
            .unwrap_or_default(),
        80,
    )
}

fn github(catalog: &mut Catalog, bytes: &[u8]) -> Result<()> {
    let found: Found = serde_json::from_slice(bytes)?;
    ensure!(!found.items.is_empty(), MALFORMED);
    for item in found.items {
        let about = item.description.unwrap_or_default();
        let Ok(repo) = releases::normalize_repo(&item.full_name) else {
            continue;
        };
        // Tags are shared with unrelated projects, and templates are not mods.
        let ours = GAME.is_match(&format!(
            "{} {about} {}",
            item.full_name,
            item.topics.join(" ")
        ));
        if !ours || item.archived || item.name.to_lowercase().contains("template") {
            continue;
        }
        let mut known = same_repo(catalog, &repo);
        if !known.is_empty() {
            also(&mut known, "github");
            continue;
        }
        offer(
            catalog,
            Listing {
                id: format!("github.com:{}", repo.to_lowercase()),
                name: title(&item.name),
                author: item
                    .full_name
                    .split('/')
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
                about: short(&about, 300),
                site: "github",
                sites: vec!["github"],
                page: format!("https://github.com/{repo}"),
                repo,
                updated: item.pushed_at.unwrap_or_default(),
                listed: item.created_at.unwrap_or_default(),
                stars: item.stargazers_count,
                ready: true,
                ..Default::default()
            },
        );
    }
    Ok(())
}

// ---- What is listed, and as what ----

static PROGRAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:mods?|\bvise|\bvicehook)[\s_-]*manager\b|launcher(?:[\s_-]*v?\d[\w.-]*)?\s*$",
    )
    .unwrap()
});
static PROGRAM_ABOUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\W*(?:[^.!?\n]{0,60}?\bis )?an? [^.:!?\n]{0,70}?\b(?:mod manager|mod update checker|(?:windows|game|gta (?:vi|6)) launcher)\b").unwrap()
});
static WEAPON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:rocket|grenade|missile|rpg|flare|fireworks?|harpoon|net|bomb|web|snowball)[\s_-]*launcher|\bfor\b.*launcher").unwrap()
});
/// Mods that get around paying for a subscription.
static UNPAID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:unlock|bypass|free|stub|crack|enable)\w*[^.\n]{0,40}\bgta\s*(?:\+|plus\b)|\bentitlement\b").unwrap()
});
static UNPAID_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)gta[\s._-]*(?:\+|plus(?:[^h]|$))").unwrap());

fn unpaid(name: &str, about: &str) -> bool {
    UNPAID_NAME.is_match(name) || UNPAID.is_match(about)
}

/// Launchers and mod managers are programs of their own, not mods.
fn refused(name: &str, about: &str) -> bool {
    unpaid(name, about)
        || (PROGRAM.is_match(name) && !WEAPON.is_match(name))
        || PROGRAM_ABOUT.is_match(about)
}

fn offer(catalog: &mut Catalog, mut listing: Listing) {
    if refused(&listing.name, &listing.about) || catalog.find(&listing.id).is_some() {
        return;
    }
    if listing.kind.is_empty() {
        listing.kind = genre(&listing.name, &listing.about);
    }
    catalog.mods.push(listing);
}

/// Sort by the author's own words. A word in the name counts double, because one passing
/// mention in the description is not what a mod is about.
fn genre(name: &str, about: &str) -> &'static str {
    const KINDS: [(&str, &[&str]); 9] = [
        ("multiplayer", &["multiplayer", "coop", "co-op"]),
        ("menus", &["trainer", "mod menu", "menu"]),
        (
            "tools",
            &[
                "sdk",
                "toolkit",
                "save editor",
                "converter",
                "template",
                "explorer",
            ],
        ),
        (
            "fixes",
            &[
                "fix",
                "fixes",
                "fps",
                "performance",
                "crash",
                "stutter",
                "bugfix",
                "optimization",
            ],
        ),
        (
            "vehicles",
            &[
                "vehicle",
                "vehicles",
                "car",
                "cars",
                "handling",
                "drift",
                "bike",
                "bikes",
                "motorcycle",
                "helicopter",
                "plane",
                "boat",
                "tuning",
                "livery",
                "truck",
                "trucks",
                "driving",
                "garage",
                "headlights",
                "exhaust",
                "speedometer",
                "gearbox",
                "transmission",
                "wheel",
                "dealership",
            ],
        ),
        (
            "characters",
            &[
                "ped",
                "peds",
                "outfit",
                "outfits",
                "clothing",
                "clothes",
                "shirt",
                "jersey",
                "character",
                "skin",
                "skins",
                "hair",
                "tattoo",
                "tattoos",
                "wardrobe",
            ],
        ),
        (
            "audio",
            &[
                "radio",
                "sound",
                "sounds",
                "audio",
                "music",
                "voice",
                "soundtrack",
                "spotify",
                "podcast",
                "playlist",
            ],
        ),
        (
            "maps",
            &[
                "map",
                "interior",
                "interiors",
                "mlo",
                "location",
                "building",
                "buildings",
                "gps",
                "safehouse",
            ],
        ),
        (
            "graphics",
            &[
                "graphics",
                "visual",
                "visuals",
                "reshade",
                "lighting",
                "shader",
                "shaders",
                "texture",
                "textures",
                "hdr",
                "weather",
                "sky",
                "ultrawide",
                "camera",
            ],
        ),
    ];
    let (name, about) = (name.to_lowercase(), about.to_lowercase());
    let hits = |text: &str, words: &[&str]| {
        let own: HashSet<_> = text.split(|c: char| !c.is_alphanumeric()).collect();
        words
            .iter()
            .filter(|w| {
                if w.contains([' ', '-']) {
                    text.contains(*w)
                } else {
                    own.contains(*w)
                }
            })
            .count()
    };
    let best = KINDS
        .iter()
        .map(|(kind, words)| (2 * hits(&name, words) + hits(&about, words), *kind));
    best.fold((1, "gameplay"), |a, b| if b.0 > a.0 { b } else { a })
        .1
}

// ---- Reading and keeping the lists ----

const MALFORMED: &str = "The mod list could not be read.";
const UNSIGNED: &str =
    "aVIary’s signature does not match this list, so Cider did not use it. Try again later.";

#[derive(Default, Serialize, Deserialize)]
struct Stamp {
    at: u64,
    #[serde(default)]
    tag: Option<String>,
    /// Whether the signature of the kept list was checked. Older versions did not.
    #[serde(default)]
    signed: bool,
}

/// Whether `signature` was made for exactly these bytes with the key's other half.
fn genuine(key: &str, bytes: &[u8], signature: &[u8]) -> bool {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let (Ok(key), Ok(signature)) = (
        STANDARD.decode(key),
        STANDARD.decode(signature.trim_ascii()),
    ) else {
        return false;
    };
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key)
        .verify(bytes, &signature)
        .is_ok()
}

struct Source {
    id: &'static str,
    hours: u64,
    read: fn(&mut Catalog, &[u8]) -> Result<()>,
}

const SOURCES: [Source; 3] = [
    Source {
        id: "aviary",
        hours: 6,
        read: aviary,
    },
    Source {
        id: "portwatch",
        hours: 2,
        read: portwatch,
    },
    Source {
        id: "github",
        hours: 6,
        read: github,
    },
];

fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    read_optional(path, MAX_LIST)
        .ok()
        .flatten()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn fetch(id: &str, tag: Option<&str>) -> Result<Option<(Vec<u8>, Option<String>)>> {
    if id == "aviary" {
        let Some(list) = releases::list(AVIARY, tag, MAX_LIST)? else {
            return Ok(None);
        };
        let (signature, _) =
            releases::list(&format!("{AVIARY}.sig"), None, 4096)?.context(UNSIGNED)?;
        ensure!(genuine(AVIARY_KEY, &list.0, &signature), UNSIGNED);
        return Ok(Some(list));
    }
    if id == "portwatch" {
        return releases::list(PORTWATCH, tag, MAX_LIST);
    }
    let mut items: Vec<Repo> = Vec::new();
    for topic in TOPICS {
        let (bytes, _) =
            releases::list(&format!("{SEARCH}{topic}"), None, MAX_LIST)?.context(MALFORMED)?;
        let found: Found =
            serde_json::from_slice(&bytes).map_err(|_| anyhow::anyhow!(MALFORMED))?;
        for repo in found.items {
            if !items.iter().any(|known| known.full_name == repo.full_name) {
                items.push(repo);
            }
        }
    }
    Ok(Some((serde_json::to_vec(&Found { items })?, None)))
}

/// Bring one list up to date. A list that cannot be read leaves the kept one in place.
fn refresh(dir: &Path, source: &Source, fresh: bool) -> Result<()> {
    let (list, stamp) = (
        dir.join(format!("{}.json", source.id)),
        dir.join(format!("{}.stamp.json", source.id)),
    );
    let mut kept: Stamp = load(&stamp);
    if !list.is_file() || !trusted(source.id, &kept) {
        kept = Stamp::default();
    }
    let age = now().saturating_sub(kept.at);
    if age < if fresh { AT_LEAST } else { source.hours * 3600 } {
        return Ok(());
    }
    let tag = match fetch(source.id, kept.tag.as_deref())? {
        Some((bytes, tag)) => {
            // Never replace a good list with one that says nothing.
            (source.read)(&mut Catalog::default(), &bytes)
                .map_err(|_| anyhow::anyhow!(MALFORMED))?;
            settings::atomic_write(&list, &bytes)?;
            tag
        }
        None => kept.tag,
    };
    settings::atomic_write(
        &stamp,
        &serde_json::to_vec(&Stamp {
            at: now(),
            tag,
            signed: source.id == "aviary",
        })?,
    )
}

/// A list from before Cider checked signatures is fetched once more instead of used.
fn trusted(id: &str, stamp: &Stamp) -> bool {
    id != "aviary" || stamp.signed
}

/// Mods that turned out to have no file Cider can add, though their list cannot tell.
const NOTHING: &str = "nothing.json";
/// The author may have added a file to the same release since.
const LOOK_AGAIN: u64 = 3 * 24 * 3600;

#[derive(Serialize, Deserialize)]
struct Nothing {
    /// The release that was looked at. A newer one counts as unknown.
    release: String,
    at: u64,
}

fn release(listing: &Listing) -> String {
    format!("{} {}", listing.version, listing.updated)
}

/// From now on this mod's button opens its page instead of offering to add it.
pub(super) fn nothing_in(base: &Path, id: &str) {
    let catalog = cached(base);
    let Some(listing) = catalog.find(id).filter(|l| l.ready && l.direct.is_none()) else {
        return;
    };
    // Holds other readers off, so none keeps the lists as they were.
    let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    let path = base.join(FOLDER).join(NOTHING);
    let mut all: HashMap<String, Nothing> = load(&path);
    all.retain(|_, n| now().saturating_sub(n.at) < LOOK_AGAIN);
    all.insert(
        id.to_owned(),
        Nothing {
            release: release(listing),
            at: now(),
        },
    );
    let written = serde_json::to_vec(&all)
        .map_err(Into::into)
        .and_then(|bytes| settings::atomic_write(&path, &bytes));
    if written.is_ok() {
        *current = None;
    }
}

fn build(dir: &Path, mut errors: HashMap<&'static str, String>) -> Catalog {
    let mut catalog = Catalog::default();
    // aVIary first: it knows most about a mod, so the others only add to it.
    for source in &SOURCES {
        let list = dir.join(format!("{}.json", source.id));
        let stamp = load::<Stamp>(&dir.join(format!("{}.stamp.json", source.id)));
        let mut at = stamp.at;
        match read_optional(&list, MAX_LIST) {
            Ok(Some(bytes)) if trusted(source.id, &stamp) => {
                if (source.read)(&mut catalog, &bytes).is_err() {
                    errors.entry(source.id).or_insert_with(|| MALFORMED.into());
                }
            }
            _ => at = 0,
        }
        let listed = |m: &&Listing| m.sites.contains(&source.id);
        let count = catalog.mods.iter().filter(listed).count();
        catalog.sites.push(Site {
            id: source.id,
            count,
            at,
            error: errors.remove(source.id),
        });
    }
    catalog
        .mods
        .iter_mut()
        .filter(|m| m.kind.is_empty())
        .for_each(|m| m.kind = genre(&m.name, &m.about));
    let nothing: HashMap<String, Nothing> = load(&dir.join(NOTHING));
    for listing in catalog.mods.iter_mut().filter(|m| m.direct.is_none()) {
        listing.ready &= !nothing.get(&listing.id).is_some_and(|n| {
            n.release == release(listing) && now().saturating_sub(n.at) < LOOK_AGAIN
        });
    }
    catalog
}

type Kept = Option<(std::path::PathBuf, Arc<Catalog>)>;
static CURRENT: Mutex<Kept> = Mutex::new(None);

/// The lists as last read, without asking any site.
pub(super) fn cached(base: &Path) -> Arc<Catalog> {
    let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((dir, catalog)) = &*current
        && dir == base
    {
        return catalog.clone();
    }
    let catalog = Arc::new(build(&base.join(FOLDER), HashMap::new()));
    *current = Some((base.to_owned(), catalog.clone()));
    catalog
}

/// Ask the sites whose list is due. `fresh` when the player asked for it.
pub(super) fn update(base: &Path, fresh: bool) -> Result<Arc<Catalog>> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = base.join(FOLDER);
    std::fs::create_dir_all(&dir)?;
    let errors = std::thread::scope(|scope| {
        let tasks: Vec<_> = SOURCES
            .iter()
            .map(|s| (s.id, scope.spawn(|| refresh(&dir, s, fresh))))
            .collect();
        tasks
            .into_iter()
            .filter_map(|(id, task)| Some((id, task.join().ok()?.err()?.to_string())))
            .collect()
    });
    let catalog = Arc::new(build(&dir, errors));
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some((base.to_owned(), catalog.clone()));
    Ok(catalog)
}

/// The text of a mod's page. What the list does not say comes from its repository.
pub(super) fn text(listing: &Listing, fits: fn(&releases::Asset) -> bool) -> Text {
    let mut text = listing.text.clone();
    if listing.repo.is_empty() {
        return text;
    }
    std::thread::scope(|scope| {
        let about = text
            .about
            .is_empty()
            .then(|| scope.spawn(|| releases::readme(&listing.repo)));
        if text.changes.is_empty()
            && let Ok((notes, usable)) = releases::look(&listing.repo, fits)
        {
            text.changes = short(&notes, 12_000);
            text.nothing = listing.direct.is_none() && !usable;
        }
        if let Some(Ok(Ok(readme))) = about.map(|task| task.join()) {
            text.about = short(&readme, 20_000);
        }
    });
    text
}

#[cfg(test)]
pub(super) mod tests;
