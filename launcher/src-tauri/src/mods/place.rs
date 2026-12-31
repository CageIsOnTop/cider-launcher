//! Decide where the files of a mod go. Either its listing says so, or the folders in
//! the download do. Adapted from Palm by signup098ezxs (MIT, see third-party/palm).
use std::collections::{BTreeSet, HashSet};

use anyhow::{Result, ensure};
use serde::Deserialize;

use super::{archive::Entry, ext_is, runtime_file, runtime_folder, safe_name};

pub(super) const UNPLACED: &str =
    "This mod has files Cider cannot place by itself. Follow the author's steps instead.";
pub(super) const NO_MOD: &str = "No mod found in this file.";
/// What makes a folder in `packages` a mod to VISE.
pub(super) const MANIFEST: &str = "vise.mod.json";
pub(super) const NOT_A_MOD: &str = "This is not a 64-bit Windows mod file.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Root {
    /// Beside `cider.exe`.
    Exe,
    Mods,
    Plugins,
    Scripts,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Placed {
    pub root: Root,
    /// Relative to the root, with forward slashes.
    pub rel: String,
    pub bytes: Vec<u8>,
    /// The player's own version survives an update.
    pub keep: bool,
}

#[derive(Debug, Default)]
pub(super) struct Plan {
    pub files: Vec<Placed>,
    /// Programs and stand-in system files that stay out.
    pub left: Vec<String>,
    pub vise: bool,
    pub hook: bool,
}

/// One line of a listing's instructions, such as `plugins/**` to `{exe}/plugins/`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct Rule {
    pub from: String,
    pub to: String,
}

fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn under<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    if dir.is_empty() {
        Some(path)
    } else {
        path.strip_prefix(dir)?.strip_prefix('/')
    }
}

fn any_ext(name: &str, list: &[&str]) -> bool {
    list.iter().any(|ext| ext_is(name, ext))
}

fn library(name: &str) -> bool {
    any_ext(name, &["asi", "dll"])
}

pub(super) fn loadable(name: &str) -> bool {
    library(name) || ext_is(name, "luau")
}

/// Settings a player may have changed.
pub(super) fn is_config(name: &str) -> bool {
    any_ext(name, &["ini", "json", "toml", "cfg"])
}

/// What Windows starts by itself or on a double click.
fn is_program(name: &str) -> bool {
    any_ext(
        name,
        &[
            "exe", "msi", "msix", "scr", "com", "pif", "bat", "cmd", "ps1", "vbs", "vbe", "wsf",
            "hta", "lnk", "reg", "jar",
        ],
    )
}

/// A file named like a Windows library is loaded in its place.
fn stand_in(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    runtime_file(&name)
        || name.ends_with("_proxy.dll")
        || matches!(
            name.as_str(),
            "xinput1_3.dll"
                | "xinput9_1_0.dll"
                | "dinput8.dll"
                | "dxgi.dll"
                | "d3d12.dll"
                | "d3d11.dll"
                | "winmm.dll"
                | "version.dll"
                | "winhttp.dll"
                | "dsound.dll"
                | "dbghelp.dll"
                | "bcrypt.dll"
        )
}

/// Mixing packed parts of VISE with the installed one breaks it.
fn vise_part(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name == "vise_core.dll" || (name.starts_with("vise-") && ext_is(&name, "asi"))
}

fn is_paper(path: &str) -> bool {
    let name = base(path).to_ascii_lowercase();
    let stem = name.split(['.', '-', '_']).next().unwrap_or_default();
    ext_is(&name, "md")
        || name.ends_with("sums.txt")
        || (any_ext(&name, &["txt", "rst", "html", "pdf", "url"]) || !name.contains('.'))
            && [
                "readme",
                "license",
                "licence",
                "licenses",
                "notice",
                "notices",
                "changelog",
                "install",
                "credits",
                "version",
                "third",
                "copying",
            ]
            .contains(&stem)
}

fn side_folder(path: &str) -> bool {
    parent(path).split('/').any(|dir| {
        [
            "source",
            "src",
            "sdk",
            "docs",
            "doc",
            ".github",
            "tests",
            "test",
            "examples",
            "licenses",
            "screenshots",
            "tools",
            "installer",
            "__macosx",
            ".git",
        ]
        .contains(&dir.to_ascii_lowercase().as_str())
    })
}

pub(super) fn windows_x64(bytes: &[u8]) -> bool {
    let word = |at: usize| {
        bytes
            .get(at..at.checked_add(4)?)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
    };
    bytes.starts_with(b"MZ")
        && word(0x3c).is_some_and(|pe| {
            let pe = pe as usize;
            word(pe) == Some(0x4550)
                && bytes.get(pe.saturating_add(4)..pe.saturating_add(6)) == Some(&[0x64, 0x86])
        })
}

/// Whether a library names another one in its import table.
fn imports(bytes: &[u8], library: &str) -> bool {
    let word = |at: usize| {
        Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize)
    };
    let half = |at: usize| {
        Some(u16::from_le_bytes(bytes.get(at..at.checked_add(2)?)?.try_into().ok()?) as usize)
    };
    let found = || {
        let pe = word(0x3c)?;
        let optional = pe.checked_add(24)?;
        let sections = optional.checked_add(half(pe.checked_add(20)?)?)?;
        let count = half(pe.checked_add(6)?)?;
        let offset = |rva: usize| {
            (0..count).find_map(|i| {
                let at = sections.checked_add(i * 40)?;
                let (size, start, raw) = (
                    word(at + 8)?.max(word(at + 16)?),
                    word(at + 12)?,
                    word(at + 20)?,
                );
                (start..start.checked_add(size)?)
                    .contains(&rva)
                    .then(|| rva - start + raw)
            })
        };
        let table = offset(word(optional.checked_add(120)?)?)?;
        for i in 0..512 {
            let name = word(table.checked_add(i * 20 + 12)?)?;
            if name == 0 {
                break;
            }
            if text_eq(bytes.get(offset(name)?..)?, library) {
                return Some(());
            }
        }
        None
    };
    found().is_some()
}

fn text_eq(bytes: &[u8], text: &str) -> bool {
    bytes
        .get(..text.len())
        .is_some_and(|b| b.eq_ignore_ascii_case(text.as_bytes()))
        && bytes.get(text.len()) == Some(&0)
}

fn contains(bytes: &[u8], text: &[u8]) -> bool {
    bytes.windows(text.len()).any(|part| part == text)
}

fn wildcard(pattern: &str, name: &str) -> bool {
    let (pattern, name) = (pattern.to_lowercase(), name.to_lowercase());
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let parts: Vec<_> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    rest.ends_with(last)
}

/// The part of `path` a rule copies, if it names it.
fn matched<'a>(from: &str, path: &'a str) -> Option<&'a str> {
    let (dir, deep) = match from.strip_suffix("**") {
        Some(dir) => (dir.trim_end_matches('/'), true),
        None => (from, false),
    };
    let wanted: Vec<_> = dir.split('/').filter(|p| !p.is_empty()).collect();
    let parts: Vec<_> = path.split('/').collect();
    let fits =
        wanted.len() <= parts.len() && wanted.iter().zip(&parts).all(|(a, b)| wildcard(a, b));
    if !fits || (deep && parts.len() == wanted.len()) || (!deep && parts.len() != wanted.len()) {
        return None;
    }
    let skip = if deep { wanted.len() } else { parts.len() - 1 };
    Some(&path[parts[..skip].iter().map(|p| p.len() + 1).sum()..])
}

fn destination(to: &str, rel: &str) -> Option<(Root, String)> {
    let (root, rest) = match to.strip_prefix("{mods}") {
        Some(rest) => (Root::Mods, rest),
        None => (Root::Exe, to.strip_prefix("{exe}")?),
    };
    let rest = rest.strip_prefix('/')?;
    let path = if rest.is_empty() || rest.ends_with('/') {
        format!("{rest}{rel}")
    } else {
        rest.to_owned()
    };
    if root == Root::Exe
        && let Some((top, below)) = path.split_once('/')
    {
        for (name, root) in [
            ("mods", Root::Mods),
            ("plugins", Root::Plugins),
            ("scripts", Root::Scripts),
        ] {
            if top.eq_ignore_ascii_case(name) {
                return Some((root, below.to_owned()));
            }
        }
    }
    Some((root, path))
}

/// Follow a listing's instructions. `loader` is set for VISE alone, whose own release
/// holds the files every other mod must not bring.
pub(super) fn by_rules(
    entries: Vec<Entry>,
    rules: &[Rule],
    keep: &[String],
    loader: bool,
) -> Result<Plan> {
    let mut plan = Plan::default();
    let keep: Vec<_> = keep.iter().filter_map(|k| destination(k, "")).collect();
    for entry in entries {
        // The most exact rule wins, whatever the order.
        let rule = rules
            .iter()
            .filter_map(|rule| {
                Some((
                    rule.from.contains('*'),
                    rule.from.len(),
                    rule,
                    matched(&rule.from, &entry.path)?,
                ))
            })
            .min_by_key(|(open, len, ..)| (*open, usize::MAX - len));
        let Some((_, _, rule, rel)) = rule else {
            continue;
        };
        let Some((root, rel)) = destination(&rule.to, rel) else {
            anyhow::bail!(UNPLACED)
        };
        // `{mods}/songs/` keeps everything in that folder. All of `mods` would keep the mod itself.
        let kept = keep.iter().any(|(r, p)| {
            *r == root
                && if p.ends_with('/') {
                    rel.get(..p.len()).is_some_and(|top| top.eq_ignore_ascii_case(p))
                } else {
                    p.eq_ignore_ascii_case(&rel)
                }
        });
        push(&mut plan, entry, root, rel, kept, loader);
    }
    for rule in rules
        .iter()
        .filter(|r| !r.from.contains('*') && loadable(&r.from))
    {
        let name = base(&rule.from);
        ensure!(
            plan.files
                .iter()
                .any(|f| base(&f.rel).eq_ignore_ascii_case(base(&rule.to))
                    || base(&f.rel).eq_ignore_ascii_case(name))
                || plan.left.iter().any(|f| base(f).eq_ignore_ascii_case(name)),
            UNPLACED
        );
    }
    check(plan, loader)
}

fn push(plan: &mut Plan, entry: Entry, root: Root, rel: String, keep: bool, loader: bool) {
    let name = base(&rel);
    let foreign = !loader && (stand_in(name) || vise_part(name));
    // Beside the program itself only settings and folders made for mods are safe.
    let exposed = !loader
        && root == Root::Exe
        && !rel.contains('/')
        && !is_config(name)
        && !ext_is(name, "txt");
    if is_program(name) || foreign || exposed {
        plan.vise |= vise_part(name);
        plan.left.push(entry.path);
        return;
    }
    let keep = keep || (is_config(name) && !name.eq_ignore_ascii_case(MANIFEST));
    plan.files.push(Placed {
        root,
        rel,
        bytes: entry.bytes,
        keep,
    });
}

/// A VISE package belongs in `packages/<id>` as it is, so its own folders are not looked into.
fn packed(entries: Vec<Entry>) -> Vec<Entry> {
    #[derive(Deserialize)]
    struct Manifest {
        id: String,
    }
    let homes: Vec<_> = entries
        .iter()
        .filter(|e| base(&e.path).eq_ignore_ascii_case(MANIFEST))
        .filter(|e| {
            !parent(&e.path)
                .split('/')
                .any(|dir| dir.eq_ignore_ascii_case("packages"))
        })
        .filter_map(|e| {
            let manifest: Manifest = serde_json::from_slice(&e.bytes).ok()?;
            safe_name(&manifest.id).then(|| (parent(&e.path).to_owned(), manifest.id))
        })
        .collect();
    let mut entries = entries;
    for entry in &mut entries {
        let home = homes
            .iter()
            .filter_map(|(dir, id)| Some((dir.len(), id, under(&entry.path, dir)?)))
            .max_by_key(|(len, ..)| *len);
        if let Some((_, id, rel)) = home {
            entry.path = format!("packages/{id}/{rel}");
        }
    }
    entries
}

/// Without instructions: use `mods`, `plugins`, `scripts` and `packages` folders when the download has
/// them. Otherwise place its libraries by what they are made for.
pub(super) fn by_shape(entries: Vec<Entry>) -> Result<Plan> {
    let entries = packed(entries);
    let mut plan = Plan::default();
    let folder = |name: &str| match name.to_ascii_lowercase().as_str() {
        "mods" => Some(Root::Mods),
        "plugins" => Some(Root::Plugins),
        "scripts" => Some(Root::Scripts),
        "packages" => Some(Root::Exe),
        _ => None,
    };
    // The first such folder on the way to a file that loads. What is above it is packaging.
    let mut tops = BTreeSet::new();
    for entry in entries.iter().filter(|e| !side_folder(&e.path)) {
        let parts: Vec<_> = parent(&entry.path).split('/').collect();
        if (loadable(&entry.path)
            || ext_is(&entry.path, "rpf")
            || base(&entry.path).eq_ignore_ascii_case(MANIFEST))
            && let Some(at) = parts.iter().position(|p| folder(p).is_some())
        {
            tops.insert(parts[..at].join("/"));
        }
    }
    if !tops.is_empty() {
        let top = choose(&tops)?;
        for entry in entries {
            let placed = under(&entry.path, &top)
                .and_then(|rel| rel.split_once('/'))
                .and_then(|(dir, rel)| match folder(dir)? {
                    Root::Exe => Some((Root::Exe, format!("packages/{rel}"))),
                    root => Some((root, rel.to_owned())),
                });
            match placed {
                Some((root, rel)) if rel.contains('/') || !is_paper(&rel) => {
                    push(&mut plan, entry, root, rel, false, false)
                }
                Some(_) => (),
                // A library outside those folders belongs somewhere this cannot know.
                None if library(&entry.path)
                    && !side_folder(&entry.path)
                    && under(&entry.path, &top).is_some() =>
                {
                    plan.left.push(entry.path)
                }
                None => (),
            }
        }
        return check(plan, false);
    }

    let mut dirs: BTreeSet<_> = entries
        .iter()
        .filter(|e| loadable(&e.path) && !side_folder(&e.path))
        .map(|e| parent(&e.path).to_owned())
        .collect();
    let all = dirs.clone();
    // A folder below another one with libraries is part of it, not an alternative.
    dirs.retain(|dir| {
        !all.iter()
            .any(|other| other != dir && under(dir, other).is_some())
    });
    ensure!(!dirs.is_empty(), NO_MOD);
    let dir = choose(&dirs)?;
    let libraries: Vec<_> = entries
        .iter()
        .filter(|e| parent(&e.path) == dir && library(&e.path))
        .collect();
    let plugin = libraries
        .iter()
        .any(|e| contains(&e.bytes, b"vise_plugin_init"));
    let any = !libraries.is_empty();
    for entry in entries {
        let Some(rel) = under(&entry.path, &dir).map(str::to_owned) else {
            continue;
        };
        if side_folder(&entry.path) || (is_paper(&rel) && !rel.contains('/')) {
            continue;
        }
        let root = if ext_is(&rel, "luau") || !any {
            Root::Scripts
        } else if plugin {
            Root::Plugins
        } else {
            Root::Mods
        };
        push(&mut plan, entry, root, rel, false, false);
    }
    check(plan, false)
}

/// One version for each launcher is common. Cider loads what is made for the project it comes from.
fn choose(options: &BTreeSet<String>) -> Result<String> {
    let made: Vec<_> = options
        .iter()
        .filter(|o| o.to_ascii_lowercase().contains("vodka"))
        .collect();
    match (options.len(), &made[..]) {
        (1, _) => Ok(options.first().cloned().unwrap_or_default()),
        (_, [one]) => Ok((*one).clone()),
        _ => anyhow::bail!(UNPLACED),
    }
}

fn check(mut plan: Plan, loader: bool) -> Result<Plan> {
    let mut seen = HashSet::new();
    let mut useful = false;
    for file in &plan.files {
        let direct = !file.rel.contains('/');
        let top = file.rel.split('/').next().unwrap_or_default();
        ensure!(
            file.rel
                .split('/')
                .all(|part| safe_name(part) && !part.eq_ignore_ascii_case(".disabled"))
                && seen.insert((file.root, file.rel.to_lowercase()))
                && (direct || file.root != Root::Exe || !runtime_folder(top)),
            UNPLACED
        );
        // The game's own archives are never replaced. Mods read theirs from a folder.
        ensure!(!ext_is(&file.rel, "rpf") || !direct, UNPLACED);
        let loads = direct
            && match file.root {
                Root::Mods => library(&file.rel),
                Root::Plugins => ext_is(&file.rel, "asi"),
                Root::Scripts => ext_is(&file.rel, "luau"),
                Root::Exe => false,
            };
        if loads && library(&file.rel) {
            ensure!(windows_x64(&file.bytes), NOT_A_MOD);
            plan.hook |= file.root == Root::Mods && imports(&file.bytes, "vicehook.dll");
        }
        let streamed = !direct
            && (file.root == Root::Mods
                && ["stream", "common", "platform"].contains(&top.to_ascii_lowercase().as_str())
                || file.root == Root::Exe && top.eq_ignore_ascii_case("packages"));
        useful |= loads || streamed;
        plan.vise |= streamed || matches!(file.root, Root::Plugins | Root::Scripts);
    }
    ensure!(
        useful,
        if plan.left.is_empty() {
            NO_MOD
        } else {
            UNPLACED
        }
    );
    // It cannot need itself.
    plan.vise &= !loader;
    plan.hook &= !plan
        .files
        .iter()
        .any(|f| f.rel.eq_ignore_ascii_case("vicehook.dll"));
    Ok(plan)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The smallest header `windows_x64` accepts, then `tail`.
    pub fn module(tail: &str) -> Vec<u8> {
        let mut bytes = vec![0; 0x40];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[0x3c] = 0x40;
        bytes.extend(b"PE\0\0\x64\x86");
        bytes.extend(tail.as_bytes());
        bytes
    }

    fn entries(paths: &[&str]) -> Vec<Entry> {
        paths
            .iter()
            .map(|p| Entry {
                path: (*p).into(),
                bytes: module(""),
            })
            .collect()
    }

    fn shown(plan: &Plan) -> Vec<String> {
        plan.files
            .iter()
            .map(|f| format!("{:?}/{}", f.root, f.rel))
            .collect()
    }

    fn rule(from: &str, to: &str) -> Rule {
        Rule {
            from: from.into(),
            to: to.into(),
        }
    }

    #[test]
    fn follows_a_listing() {
        let rules = [
            rule("Pack/plugins/*.asi", "{exe}/plugins/"),
            rule("Pack/plugins/data/**", "{exe}/plugins/data/"),
            rule("Pack/x.dll", "{mods}/"),
            rule("Pack/a.ini", "{exe}/"),
            rule("Pack/old.asi", "{exe}/plugins/new.asi"),
            rule("Pack/tool.exe", "{mods}/"),
        ];
        let files = [
            "Pack/plugins/One.asi",
            "Pack/plugins/data/deep/a.png",
            "Pack/x.dll",
            "Pack/a.ini",
            "Pack/old.asi",
            "Pack/tool.exe",
            "Pack/other.txt",
        ];
        let plan = by_rules(entries(&files), &rules, &["{exe}/a.ini".into()], false).unwrap();
        assert_eq!(
            shown(&plan),
            [
                "Plugins/One.asi",
                "Plugins/data/deep/a.png",
                "Mods/x.dll",
                "Exe/a.ini",
                "Plugins/new.asi"
            ]
        );
        assert_eq!(plan.left, ["Pack/tool.exe"]);
        assert!(plan.vise && plan.files[3].keep && !plan.files[0].keep);
        assert!(
            by_rules(entries(&files[..2]), &rules, &[], false).is_err(),
            "a named file is missing"
        );
        assert!(
            by_rules(
                entries(&["x.dll"]),
                &[rule("x.dll", "{mods}/../")],
                &[],
                false
            )
            .is_err()
        );
        assert!(by_rules(entries(&["x.dll"]), &[rule("x.dll", "C:/")], &[], false).is_err());
    }

    #[test]
    fn a_listing_can_keep_a_whole_folder() {
        let rules = [rule("mods/**", "{mods}/"), rule("plugins/**", "{exe}/plugins/")];
        let files = [
            "mods/Phone.asi",
            "mods/iFruit/tones/a.png",
            "mods/ifruit2/a.png",
            "plugins/radio/music/one.txt",
            "plugins/radio/a.png",
        ];
        let keep = ["{mods}/ifruit/", "{exe}/plugins/radio/music/", "{mods}/"].map(str::to_owned);
        let plan = by_rules(entries(&files), &rules, &keep, false).unwrap();
        let kept: Vec<_> = plan.files.iter().map(|f| f.keep).collect();
        assert_eq!(kept, [false, true, false, true, false]);
    }

    #[test]
    fn only_the_loader_may_bring_loader_files() {
        let rules = [
            rule("xinput1_4.dll", "{exe}/"),
            rule("vise_core.dll", "{exe}/"),
            rule("plugins/*.asi", "{exe}/plugins/"),
        ];
        let files = ["xinput1_4.dll", "vise_core.dll", "plugins/vise-luau.asi"];
        assert_eq!(
            by_rules(entries(&files), &rules, &[], true)
                .unwrap()
                .files
                .len(),
            3
        );
        assert!(by_rules(entries(&files), &rules, &[], false).is_err());
        let plan = by_rules(
            entries(&["dxgi.dll", "mods/a.asi"]),
            &[rule("dxgi.dll", "{exe}/"), rule("mods/a.asi", "{mods}/")],
            &[],
            false,
        )
        .unwrap();
        assert_eq!(
            (shown(&plan), plan.left),
            (vec!["Mods/a.asi".to_owned()], vec!["dxgi.dll".to_owned()])
        );
    }

    #[test]
    fn reads_the_layout_of_a_download() {
        for (files, expected) in [
            (
                &[
                    "M-1.0/mods/a.asi",
                    "M-1.0/mods/a/b.png",
                    "M-1.0/plugins/c.asi",
                    "M-1.0/README.md",
                ][..],
                &["Mods/a.asi", "Mods/a/b.png", "Plugins/c.asi"][..],
            ),
            (
                &["for vodka/mods/a.asi", "for larp/mods/a.asi"],
                &["Mods/a.asi"],
            ),
            (
                &[
                    "Pack/One.asi",
                    "Pack/One.ini",
                    "Pack/art/x.png",
                    "Pack/README.md",
                    "Pack/src/main.cpp",
                ],
                &["Mods/One.asi", "Mods/One.ini", "Mods/art/x.png"],
            ),
            (
                &["cars.luau", "lib/x.luau"],
                &["Scripts/cars.luau", "Scripts/lib/x.luau"],
            ),
            (&["x.asi", "setup.exe", "install.bat"], &["Mods/x.asi"]),
            (&["mods/stream/car.rpf"], &["Mods/stream/car.rpf"]),
            (
                &[
                    "Pack/packages/shop/vise.mod.json",
                    "Pack/packages/shop/scripts/main.luau",
                    "Pack/mods/hook.asi",
                ],
                &[
                    "Exe/packages/shop/vise.mod.json",
                    "Exe/packages/shop/scripts/main.luau",
                    "Mods/hook.asi",
                ],
            ),
        ] {
            assert_eq!(
                shown(&by_shape(entries(files)).unwrap()),
                expected,
                "{files:?}"
            );
        }
        for bad in [
            &["v1/x.asi", "v2/x.asi"][..],
            &["readme.txt"],
            &["kernel32.dll"],
            &["update/x64/common.rpf"],
            &["x.asi", "game.rpf"],
            &["setup.exe"],
            &["vise_core.dll", "xinput1_4.dll"],
        ] {
            assert!(by_shape(entries(bad)).is_err(), "{bad:?}");
        }
        let bad = vec![Entry {
            path: "x.asi".into(),
            bytes: b"<html>Sign in</html>".to_vec(),
        }];
        assert!(by_shape(bad).is_err());
        // The folder of a package alone, whatever the download calls it.
        for top in ["", "Shop-1.0/"] {
            let mut files = entries(&[&format!("{top}scripts/main.luau")]);
            files.push(Entry {
                path: format!("{top}vise.mod.json"),
                bytes: br#"{"schema":"vise.mod.v1","id":"shop"}"#.to_vec(),
            });
            let plan = by_shape(files).unwrap();
            assert_eq!(
                shown(&plan),
                [
                    "Exe/packages/shop/scripts/main.luau",
                    "Exe/packages/shop/vise.mod.json"
                ]
            );
            assert!(plan.vise && !plan.files[1].keep);
        }
        let plugin = by_shape(vec![Entry {
            path: "x.asi".into(),
            bytes: module("vise_plugin_init\0"),
        }])
        .unwrap();
        assert!(plugin.vise && plugin.files[0].root == Root::Plugins);
    }

    #[test]
    fn finds_the_loader_a_library_imports() {
        // One section at 0x1000 that maps to 0x200, with a table of one import.
        let mut pe = vec![0; 0x400];
        let mut put = |at: usize, value: u32| pe[at..at + 4].copy_from_slice(&value.to_le_bytes());
        put(0, 0x5a4d);
        put(0x3c, 0x40);
        put(0x40, 0x4550);
        put(0x44, 0x0001_8664);
        put(0x54, 0x00f0);
        let (optional, section) = (0x58, 0x58 + 0xf0);
        put(optional + 120, 0x1000);
        put(section + 8, 0x200);
        put(section + 12, 0x1000);
        put(section + 16, 0x200);
        put(section + 20, 0x200);
        put(0x200 + 12, 0x1080);
        pe[0x280..0x28c].copy_from_slice(b"ViceHook.dll");
        assert!(windows_x64(&pe) && imports(&pe, "vicehook.dll"));
        assert!(!imports(&pe, "kernel32.dll") && !imports(&pe, "vicehook.dl"));
        for cut in 0..pe.len() {
            imports(&pe[..cut], "vicehook.dll");
        }
    }

    #[test]
    fn wildcards_stay_inside_their_folder() {
        assert_eq!(matched("a/**", "a/b/c"), Some("b/c"));
        assert_eq!(matched("a/*.ini", "a/x.INI"), Some("x.INI"));
        assert_eq!(
            matched("*Lights*.asi", "MyLights-2.asi"),
            Some("MyLights-2.asi")
        );
        assert_eq!(matched("**", "a/b"), Some("a/b"));
        for (from, path) in [
            ("a/*.ini", "a/b/x.ini"),
            ("a/**", "a"),
            ("a/**", "ab/c"),
            ("a", "a/b"),
            ("x*y", "xz"),
        ] {
            assert_eq!(matched(from, path), None, "{from} {path}");
        }
    }
}
