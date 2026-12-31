//! Find the mod that crashes the game: some mods are switched on, the player plays and says
//! how it went, and the rest follows from the answers. Adapted from Palm by signup098ezxs
//! (MIT, see third-party/palm).
//!
//! What always holds: the game ran with every mod in `good`, and crashed with `good` and
//! `suspects` on. So the last suspect made the difference, also when two mods only crash together.
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::{list, packages, place, read_optional, updates::switchable};
use crate::{Launcher, Reply, change_mod_files, config::Config, settings};

const FILE: &str = "mod-search.json";
const ACTIVE: &str = "Finish the search for the crashing mod first.";
const STALE: &str = "The search changed. Refresh and try again.";

/// Mods that are switched together: one mod, or one with the mods it needs.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct Group {
    names: Vec<String>,
    files: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct Hunt {
    exe: PathBuf,
    groups: Vec<Group>,
    /// Loaders, which stay on.
    fixed: Vec<String>,
    /// Whether the game crashed, for every try so far. The first is with all of the mods off.
    answers: Vec<bool>,
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// Play with these groups on. `suspects` are still in question.
    Try {
        on: Vec<usize>,
        suspects: usize,
    },
    Found(usize),
    /// It also crashes without any of them.
    Neither,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct View {
    /// try, found or neither
    state: &'static str,
    /// The mods that are on for this try, or the one that was found.
    mods: Vec<String>,
    fixed: Vec<String>,
    total: usize,
    /// How many more times the game must be started at most.
    left: u32,
    tries: usize,
}

impl Hunt {
    fn step(&self) -> Step {
        let mut answers = self.answers.iter();
        let (mut good, mut suspects): (Vec<usize>, Vec<usize>) =
            (vec![], (0..self.groups.len()).collect());
        match answers.next() {
            None => {
                return Step::Try {
                    on: vec![],
                    suspects: suspects.len(),
                };
            }
            Some(true) => return Step::Neither,
            Some(false) => {}
        }
        while suspects.len() > 1 {
            let rest = suspects.split_off(suspects.len() / 2);
            match answers.next() {
                None => {
                    let all = suspects.len() + rest.len();
                    good.extend(suspects);
                    return Step::Try {
                        on: good,
                        suspects: all,
                    };
                }
                Some(true) => {}
                Some(false) => good.extend(std::mem::replace(&mut suspects, rest)),
            }
        }
        suspects.first().map_or(Step::Neither, |i| Step::Found(*i))
    }

    /// The files that are off for the present step. Once the mod is found, only that one.
    fn off(&self) -> BTreeSet<PathBuf> {
        let step = self.step();
        let off = |i: &usize| match &step {
            Step::Try { on, .. } => !on.contains(i),
            Step::Found(found) => i == found,
            Step::Neither => false,
        };
        (0..self.groups.len())
            .filter(off)
            .flat_map(|i| self.groups[i].files.clone())
            .collect()
    }

    fn apply(&self, config: &Config) -> Result<()> {
        let off = self.off();
        packages::switch(config, self.files(), &|key| !off.contains(key))
    }

    fn files(&self) -> Vec<PathBuf> {
        self.groups.iter().flat_map(|g| g.files.clone()).collect()
    }

    fn view(&self) -> View {
        let names = |of: &[usize]| {
            of.iter()
                .flat_map(|i| self.groups[*i].names.clone())
                .collect()
        };
        let halvings = |n: usize| n.next_power_of_two().trailing_zeros();
        let (state, mods, left) = match self.step() {
            // The first try only shows that the mods are the cause.
            Step::Try { on, suspects } => (
                "try",
                names(&on),
                halvings(suspects) + u32::from(self.answers.is_empty()),
            ),
            Step::Found(i) => ("found", names(&[i]), 0),
            Step::Neither => ("neither", vec![], 0),
        };
        View {
            state,
            mods,
            fixed: self.fixed.clone(),
            total: self.groups.len(),
            left,
            tries: self.answers.len(),
        }
    }
}

fn load(base: &Path) -> Result<Option<Hunt>> {
    let bytes = read_optional(&base.join(FILE), 4 * 1024 * 1024)?;
    bytes
        .map(|b| serde_json::from_slice(&b).context(STALE))
        .transpose()
}

fn store(base: &Path, hunt: Option<&Hunt>) -> Result<()> {
    match hunt {
        Some(hunt) => settings::atomic_write(&base.join(FILE), &serde_json::to_vec_pretty(hunt)?),
        None => Ok(std::fs::remove_file(base.join(FILE))?),
    }
}

pub(super) fn view(base: &Path) -> Result<Option<View>> {
    Ok(load(base)?.map(|hunt| hunt.view()))
}

/// Other changes to the switches would make the answers worthless.
pub(crate) fn idle(base: &Path) -> Result<()> {
    ensure!(load(base)?.is_none(), ACTIVE);
    Ok(())
}

fn loader(id: &str, file: &str) -> bool {
    let file = file.to_ascii_lowercase();
    id == packages::VISE
        || id == "vicehook"
        || file == "vicehook.dll"
        || (file.starts_with("vise-") && file.ends_with(".asi"))
}

fn start(base: &Path, config: &Config) -> Result<Hunt> {
    idle(base)?;
    let list = list(config);
    ensure!(
        !config.launch.disable_native_mods && !list.no_mods,
        "Turn on Native mods first."
    );
    let all = packages::load(base)?;
    let mut hunt = Hunt {
        exe: config.paths.larp_exe.clone(),
        ..Default::default()
    };
    // Each group with the packages in it and what those need.
    let mut of: Vec<(Vec<String>, Vec<String>, Group)> = Vec::new();
    for (path, key) in switchable(&list) {
        if path != key {
            continue;
        }
        // A VISE package is known by its folder.
        let named = if key.ends_with(place::MANIFEST) {
            key.parent().unwrap_or(&key)
        } else {
            &key
        };
        let file = named
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let owner = all.iter().find(|(_, p)| p.files.contains_key(&key));
        if loader(owner.map_or("", |(id, _)| id), &file) {
            let name = owner.map_or(file, |(_, p)| p.name.clone());
            if !hunt.fixed.contains(&name) {
                hunt.fixed.push(name);
            }
            continue;
        }
        match (
            owner,
            of.iter_mut()
                .find(|(ids, ..)| owner.is_some_and(|(id, _)| ids.contains(id))),
        ) {
            (_, Some((.., group))) => group.files.push(key),
            (Some((id, package)), None) => {
                of.push((
                    vec![id.clone()],
                    package.needs.clone(),
                    Group {
                        names: vec![package.name.clone()],
                        files: vec![key],
                    },
                ));
            }
            (None, None) => of.push((
                vec![],
                vec![],
                Group {
                    names: vec![file],
                    files: vec![key],
                },
            )),
        }
    }
    // A mod without the one it needs would do nothing, and so look innocent.
    while let Some((a, b)) = (0..of.len()).find_map(|a| {
        let needed = |b: &usize| *b != a && of[*b].0.iter().any(|id| of[a].1.contains(id));
        (0..of.len()).find(needed).map(|b| (a, b))
    }) {
        let (ids, needs, group) = of.remove(a.max(b));
        let into = &mut of[a.min(b)];
        into.0.extend(ids);
        into.1.extend(needs);
        into.2.names.extend(group.names);
        into.2.files.extend(group.files);
    }
    hunt.groups = of.into_iter().map(|(.., group)| group).collect();
    ensure!(
        !hunt.groups.is_empty(),
        "Turn on the mods you want to check first."
    );
    // Written first, so the way back is known whatever happens next.
    store(base, Some(&hunt))?;
    if let Err(e) = hunt.apply(config) {
        let _ = store(base, None);
        return Err(e);
    }
    Ok(hunt)
}

fn answer(base: &Path, config: &Config, crashed: bool, tries: usize) -> Result<()> {
    let mut hunt = load(base)?.context(STALE)?;
    ensure!(
        hunt.exe == config.paths.larp_exe
            && hunt.answers.len() == tries
            && matches!(hunt.step(), Step::Try { .. }),
        STALE
    );
    hunt.answers.push(crashed);
    hunt.apply(config)?;
    store(base, Some(&hunt))
}

/// Everything back on, except the mod that was found when the player wants it off.
fn stop(base: &Path, config: &Config, keep_off: bool) -> Result<()> {
    let hunt = load(base)?.context(STALE)?;
    ensure!(
        hunt.exe == config.paths.larp_exe,
        "Choose the Cider core that the search began with, then stop it."
    );
    let off = if keep_off && matches!(hunt.step(), Step::Found(_)) {
        hunt.off()
    } else {
        BTreeSet::new()
    };
    packages::switch(config, hunt.files(), &|key| !off.contains(key))?;
    store(base, None)
}

#[tauri::command]
pub fn start_mod_search(state: State<'_, Launcher>, config: Config) -> Reply<()> {
    change_mod_files(&state, || start(&state.base, &config).map(drop))
}

#[tauri::command]
pub fn answer_mod_search(
    state: State<'_, Launcher>,
    config: Config,
    crashed: bool,
    tries: usize,
) -> Reply<()> {
    change_mod_files(&state, || answer(&state.base, &config, crashed, tries))
}

#[tauri::command]
pub fn stop_mod_search(state: State<'_, Launcher>, config: Config, keep_off: bool) -> Reply<()> {
    change_mod_files(&state, || stop(&state.base, &config, keep_off))
}

#[cfg(test)]
mod tests {
    use super::super::packages::tests::Fixture;
    use super::*;

    fn hunt(groups: usize) -> Hunt {
        Hunt {
            groups: vec![Group::default(); groups],
            ..Default::default()
        }
    }

    #[test]
    fn finds_any_single_mod_and_any_pair_within_the_promised_tries() {
        for count in 1..=17 {
            for a in 0..count {
                for b in a..count {
                    let mut hunt = hunt(count);
                    let most = hunt.view().left as usize;
                    let found = loop {
                        match hunt.step() {
                            Step::Try { on, .. } => {
                                hunt.answers.push(on.contains(&a) && on.contains(&b))
                            }
                            Step::Found(i) => break i,
                            Step::Neither => panic!("{count} {a} {b}"),
                        }
                    };
                    assert_eq!(
                        found, b,
                        "the later of two is the one that made the difference"
                    );
                    assert!(
                        hunt.answers.len() <= most,
                        "{count}: {} of {most}",
                        hunt.answers.len()
                    );
                }
            }
        }
        let mut hunt = hunt(4);
        hunt.answers.push(true);
        assert_eq!(hunt.step(), Step::Neither);
    }

    #[test]
    fn switches_mods_for_each_try_and_puts_them_back() {
        let f = Fixture::new();
        for name in ["A.asi", "B.asi", "C.asi", "D.asi.disabled", "ViceHook.dll"] {
            f.put(&format!("mods/{name}"), name.as_bytes());
        }
        let on = || ["A.asi", "B.asi", "C.asi"].map(|n| f.root.join("mods").join(n).exists());
        let (base, config) = (f.base(), &f.config);
        let hunt = start(&base, config).unwrap();
        assert_eq!(
            (hunt.groups.len(), hunt.fixed.as_slice()),
            (3, &["ViceHook.dll".to_owned()][..])
        );
        assert_eq!(on(), [false; 3]);
        assert!(
            f.root.join("mods/ViceHook.dll").exists()
                && start(&base, config).is_err()
                && idle(&base).is_err()
        );
        answer(&base, config, false, 0).unwrap();
        assert!(
            answer(&base, config, false, 0).is_err(),
            "a second click does not count twice"
        );
        assert_eq!(on(), [true, false, false]);
        answer(&base, config, false, 1).unwrap();
        assert_eq!(on(), [true, true, false]);
        answer(&base, config, true, 2).unwrap();
        assert_eq!(view(&base).unwrap().unwrap().mods, ["B.asi"]);
        assert_eq!(on(), [true, false, true]);
        stop(&base, config, true).unwrap();
        assert_eq!(on(), [true, false, true]);
        assert!(f.root.join("mods/D.asi.disabled").exists());

        start(&base, config).unwrap();
        stop(&base, config, false).unwrap();
        assert_eq!(on(), [true, false, true], "a mod that was off stays off");
        idle(&base).unwrap();
    }
}
