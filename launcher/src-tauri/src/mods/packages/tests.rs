use super::super::{archive::tests::zip, place::tests::module, set_enabled};
use super::*;

pub struct Fixture {
    temp: tempfile::TempDir,
    pub config: Config,
    pub root: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("runner");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::create_dir(temp.path().join("base")).unwrap();
        let mut config = Config::default();
        config.paths.larp_exe = root.join("cider.exe");
        fs::write(&config.paths.larp_exe, []).unwrap();
        Self { temp, config, root }
    }
    pub fn base(&self) -> PathBuf {
        self.temp.path().join("base")
    }
    pub fn put(&self, rel: &str, bytes: &[u8]) -> PathBuf {
        let path = rel
            .split('/')
            .fold(self.root.clone(), |p, part| p.join(part));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }
    fn read(&self, rel: &str) -> Option<Vec<u8>> {
        fs::read(self.root.join(rel)).ok()
    }
    /// Every file below the runner, to compare before and after.
    fn tree(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(dir: &Path, into: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, into)
                } else {
                    into.insert(path.clone(), fs::read(&path).unwrap());
                }
            }
        }
        let mut all = BTreeMap::new();
        walk(&self.root, &mut all);
        all
    }
    fn prepared(&self, version: &str, files: &[(&str, &[u8])]) -> Prepared {
        let plan = place::by_shape(archive::open("x.zip", zip(files)).unwrap()).unwrap();
        let package = Package {
            name: "Rain".into(),
            version: version.into(),
            repo: "Ann/Rain".into(),
            ..Default::default()
        };
        finish("rain".into(), package, plan, true)
    }
    fn install(&self, version: &str, files: &[(&str, &[u8])]) -> Result<()> {
        install(&self.base(), &self.config, self.prepared(version, files))
    }
    /// VISE as its installer leaves it, as far as the launcher looks.
    pub fn vise(&self) {
        self.put("vise_core.dll", b"");
        let mut proxy = b"MZ...vise_core_bootstrap\0".to_vec();
        proxy.extend(
            "VISE_XINPUT_NO_BOOTSTRAP\0"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        );
        self.put("xinput1_4.dll", &proxy);
    }
    fn toggle(&self, on: bool) -> Result<()> {
        toggle(&self.base(), &self.config, "rain", on)
    }
    fn view(&self) -> Extras {
        extras(&self.base(), &self.config, &list(&self.config)).unwrap()
    }
}

#[test]
fn adds_updates_goes_back_and_removes_a_whole_mod() {
    let f = Fixture::new();
    f.put("mods/Other.asi", &module("other"));
    let start = f.tree();
    let one = module("1");
    f.install(
        "v1",
        &[
            ("mods/Rain.asi", &one),
            ("mods/rain/a.png", b"a"),
            ("plugins/Drop.asi", &one),
            ("mods/Rain.ini", b"key=F5"),
            ("README.md", b"hi"),
        ],
    )
    .unwrap();
    let first = f.tree();
    assert_eq!(first.len(), start.len() + 4);
    let view = f.view();
    assert_eq!(
        (
            view.packages[0].files.len(),
            view.packages[0].previous.as_deref()
        ),
        (1, None),
        "plugins have no switch without VISE"
    );
    assert_eq!(
        view.packages[0].needs,
        [Need {
            id: "vise".into(),
            name: "VISE".into(),
            ready: false
        }]
    );

    // A player's own settings survive. A part that is gone in the new version goes.
    f.put("mods/Rain.ini", b"key=F7");
    f.install(
        "v2",
        &[
            ("mods/Rain.asi", &module("2")),
            ("mods/rain/b.png", b"b"),
            ("plugins/Drop.asi", &one),
            ("mods/Rain.ini", b"key=F9"),
        ],
    )
    .unwrap();
    assert_eq!(
        (f.read("mods/Rain.asi"), f.read("mods/Rain.ini")),
        (Some(module("2")), Some(b"key=F7".to_vec()))
    );
    assert_eq!(
        (f.read("mods/rain/a.png"), f.read("mods/rain/b.png")),
        (None, Some(b"b".to_vec()))
    );
    assert_eq!(f.view().packages[0].previous.as_deref(), Some("v1"));

    let second = f.tree();
    restore(&f.base(), &f.config, "rain").unwrap();
    f.put("mods/Rain.ini", b"key=F5");
    assert_eq!(f.tree(), first);
    f.put("mods/Rain.ini", b"key=F7");
    restore(&f.base(), &f.config, "rain").unwrap();
    assert_eq!(f.tree(), second);
    assert_eq!(
        (
            load(&f.base()).unwrap()["rain"].version.as_str(),
            f.view().packages[0].previous.as_deref()
        ),
        ("v2", Some("v1"))
    );

    assert_eq!(
        remove(&f.base(), &f.config, "rain").unwrap(),
        Removed {
            kept: 1,
            returned: 0
        },
        "the changed settings stay"
    );
    fs::remove_file(f.root.join("mods/Rain.ini")).unwrap();
    assert_eq!(f.tree(), start);
    assert!(!f.root.join("mods/rain").exists() && f.root.join("mods").exists());
    assert!(load(&f.base()).unwrap().is_empty());
    assert_eq!(
        fs::read_dir(f.base().join(install::BACKUPS))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn a_mod_that_is_off_stays_off_and_keeps_its_way_back() {
    let f = Fixture::new();
    f.install("v1", &[("Rain.asi", &module("1"))]).unwrap();
    toggle(&f.base(), &f.config, "rain", false).unwrap();
    f.install(
        "v2",
        &[("Rain.asi", &module("2")), ("Help.dll", &module("h"))],
    )
    .unwrap();
    assert_eq!(
        (f.read("mods/Rain.asi"), f.read("mods/Rain.asi.disabled")),
        (None, Some(module("2")))
    );
    assert!(f.root.join("mods/Help.dll.disabled").exists());
    toggle(&f.base(), &f.config, "rain", true).unwrap();
    restore(&f.base(), &f.config, "rain").unwrap();
    assert_eq!(
        (f.read("mods/Rain.asi"), f.read("mods/Help.dll")),
        (Some(module("1")), None)
    );
}

#[test]
fn a_failed_change_leaves_everything_as_it_was() {
    let f = Fixture::new();
    f.install("v1", &[("Rain.asi", &module("1"))]).unwrap();
    // A file where the new version needs a folder.
    f.put("mods/zz", b"in the way");
    let (before, registry) = (f.tree(), load(&f.base()).unwrap());
    assert!(
        f.install(
            "v2",
            &[
                ("Rain.asi", &module("2")),
                ("New.dll", &module("n")),
                ("zz/a.png", b"a")
            ]
        )
        .is_err()
    );
    assert_eq!((f.tree(), load(&f.base()).unwrap()), (before, registry));
    assert!(!f.base().join(JOURNAL).exists());
}

#[test]
fn a_vise_package_is_switched_as_a_whole_folder() {
    let f = Fixture::new();
    f.vise();
    let add = |v: &str, extra: &str| {
        f.install(
            v,
            &[
                ("packages/shop/vise.mod.json", br#"{"id":"shop"}"#),
                ("packages/shop/scripts/main.luau", v.as_bytes()),
                (extra, b"x"),
            ],
        )
    };
    let start = f.tree();
    add("1", "packages/shop/assets/a.png").unwrap();
    let on = f.tree();
    assert_eq!(on.len(), start.len() + 3);
    let manifest = f.root.join("packages").join("shop").join("vise.mod.json");
    assert_eq!(f.view().packages[0].files, [manifest], "it has a switch");

    // What the mod wrote itself goes along.
    f.put("packages/shop/notes.txt", b"mine");
    f.toggle(false).unwrap();
    assert!(!f.root.join("packages/shop").exists());
    assert_eq!(
        f.read("packages/.disabled/shop/notes.txt").as_deref(),
        Some(&b"mine"[..])
    );
    assert_eq!(f.view().packages[0].files.len(), 1);

    // An update leaves it off and in one piece.
    add("2", "packages/shop/scripts/lib/new.luau").unwrap();
    assert!(!f.root.join("packages/shop").exists());
    assert_eq!(
        f.read("packages/.disabled/shop/scripts/main.luau")
            .as_deref(),
        Some(&b"2"[..])
    );
    assert!(f.read("packages/.disabled/shop/scripts/lib/new.luau").is_some());
    assert!(f.read("packages/.disabled/shop/assets/a.png").is_none());
    restore(&f.base(), &f.config, "rain").unwrap();
    assert!(!f.root.join("packages/shop").exists());

    f.toggle(true).unwrap();
    fs::remove_file(f.root.join("packages/shop/notes.txt")).unwrap();
    assert_eq!(f.tree(), on);
    // Two copies have no clear answer.
    f.put("packages/.disabled/shop/vise.mod.json", b"{}");
    assert!(f.toggle(false).is_err());
    fs::remove_dir_all(f.root.join("packages/.disabled")).unwrap();
    f.toggle(false).unwrap();
    assert_eq!(remove(&f.base(), &f.config, "rain").unwrap(), Removed::default());
    assert_eq!(f.tree(), start);
    assert!(!f.root.join("packages").exists());
}

#[test]
fn packages_lie_beside_the_scripts_folder_vise_is_set_to() {
    let f = Fixture::new();
    f.vise();
    f.put("vise.ini", b"scripts_dir = custom/scripts");
    f.install("1", &[("packages/shop/vise.mod.json", b"{}")])
        .unwrap();
    assert!(f.read("custom/packages/shop/vise.mod.json").is_some());
    f.toggle(false).unwrap();
    assert!(
        f.read("custom/packages/.disabled/shop/vise.mod.json")
            .is_some()
    );
}

#[test]
fn removing_a_mod_brings_back_what_it_replaced() {
    let f = Fixture::new();
    f.put("mods/Rain.asi", &module("by hand"));
    f.put("mods/rain/sky.png", b"my own sky");
    let start = f.tree();
    let add = |v: &str| {
        f.install(
            v,
            &[
                ("mods/Rain.asi", &module(v)),
                ("mods/rain/sky.png", v.as_bytes()),
                ("mods/rain/new.png", b"n"),
            ],
        )
        .unwrap();
    };
    // Also after updates and a way back, which use the same backups.
    add("1");
    add("2");
    add("3");
    restore(&f.base(), &f.config, "rain").unwrap();
    assert_eq!(f.read("mods/rain/sky.png").as_deref(), Some(&b"2"[..]));
    remove(&f.base(), &f.config, "rain").unwrap();
    assert_eq!(f.tree(), start);

    // Going back to the copies from before Cider and then removing the mod keeps them.
    add("1");
    restore(&f.base(), &f.config, "rain").unwrap();
    assert_eq!(f.read("mods/Rain.asi"), Some(module("by hand")));
    remove(&f.base(), &f.config, "rain").unwrap();
    assert_eq!(f.read("mods/Rain.asi"), Some(module("by hand")));
    assert_eq!(f.read("mods/rain/sky.png").as_deref(), Some(&b"my own sky"[..]));

    // A version that no longer brings the file gives it back too.
    f.put("mods/rain/sky.png", b"my own sky");
    add("1");
    f.install("2", &[("mods/Rain.asi", &module("2"))]).unwrap();
    assert_eq!(f.read("mods/rain/sky.png").as_deref(), Some(&b"my own sky"[..]));
    // What the player changed since then is theirs and stays.
    f.put("mods/Rain.asi", &module("changed"));
    assert_eq!(remove(&f.base(), &f.config, "rain").unwrap().kept, 1);
    assert_eq!(f.read("mods/Rain.asi"), Some(module("changed")));
}

#[test]
fn a_mod_added_by_an_older_cider_also_gives_its_files_back() {
    let f = Fixture::new();
    f.put("mods/Rain.asi", &module("by hand"));
    f.install("1", &[("mods/Rain.asi", &module("1"))]).unwrap();
    // The record as it was before replaced files were listed.
    let path = f.base().join(REGISTRY);
    let mut all: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    all["rain"].as_object_mut().unwrap().remove("replaced");
    fs::write(&path, serde_json::to_vec(&all).unwrap()).unwrap();
    f.install("2", &[("mods/Rain.asi", &module("2"))]).unwrap();
    remove(&f.base(), &f.config, "rain").unwrap();
    assert_eq!(f.read("mods/Rain.asi"), Some(module("by hand")));
}

#[test]
fn a_change_that_was_cut_off_is_undone_at_the_next_start() {
    let f = Fixture::new();
    let (old, theirs) = (
        f.put("mods/Old.asi", b"old"),
        f.put("mods/Theirs.ini", b"mine"),
    );
    let before = f.tree();
    let saved = backup(&f.base(), &old, b"old").unwrap();
    let added = f.root.join("mods/Added.asi");
    let steps = [
        Step {
            path: old.clone(),
            old: Some(saved.clone()),
            new: Some(sha256(b"new")),
        },
        Step {
            path: added.clone(),
            old: None,
            new: Some(sha256(b"added")),
        },
        // Changed again since, so it is not Cider's to undo.
        Step {
            path: theirs,
            old: None,
            new: Some(sha256(b"something else")),
        },
    ];
    fs::write(f.base().join(JOURNAL), serde_json::to_vec(&steps).unwrap()).unwrap();
    fs::write(&old, b"new").unwrap();
    fs::write(&added, b"added").unwrap();
    recover(&f.base()).unwrap();
    assert_eq!(f.tree(), before);
    recover(&f.base()).unwrap();

    fs::write(
        f.base().join(JOURNAL),
        serde_json::to_vec(&steps[..1]).unwrap(),
    )
    .unwrap();
    fs::write(&old, b"new").unwrap();
    fs::write(f.base().join(install::BACKUPS).join(saved), b"damaged").unwrap();
    assert!(recover(&f.base()).is_err());
    assert_eq!(
        fs::read(&old).unwrap(),
        b"new",
        "a damaged copy is never put back"
    );
}

#[test]
fn never_takes_over_what_belongs_to_another_mod_or_the_program() {
    let f = Fixture::new();
    f.install("v1", &[("Rain.asi", &module("1"))]).unwrap();
    let mut other = f.prepared("v1", &[("Rain.asi", &module("2"))]);
    other.id = "other".into();
    assert!(
        install(&f.base(), &f.config, other)
            .unwrap_err()
            .to_string()
            .contains("mods/Rain.asi")
    );
    // The same file may be shared, and stays until the last mod that brings it goes.
    let mut same = f.prepared("v1", &[("Rain.asi", &module("1"))]);
    same.id = "same".into();
    install(&f.base(), &f.config, same).unwrap();
    remove(&f.base(), &f.config, "rain").unwrap();
    assert!(f.root.join("mods/Rain.asi").exists());
    remove(&f.base(), &f.config, "same").unwrap();
    assert!(!f.root.join("mods/Rain.asi").exists());

    f.put("packages/world.bin", b"the game's");
    let mut exe = f.prepared("v1", &[("Rain.asi", &module("1"))]);
    exe.files.push(Placed {
        root: Root::Exe,
        rel: "packages/world.bin".into(),
        bytes: b"new".to_vec(),
        keep: false,
    });
    assert!(install(&f.base(), &f.config, exe).is_err());
    assert_eq!(f.read("packages/world.bin").unwrap(), b"the game's");

    f.put("xinput1_4.dll", b"someone's");
    let mut vise = f.prepared("v1", &[("Rain.asi", &module("1"))]);
    vise.id = VISE.into();
    assert!(
        install(&f.base(), &f.config, vise).is_err(),
        "VISE that came another way is left alone"
    );
}

#[test]
fn asks_before_adding_a_file_and_adds_exactly_that() {
    let f = Fixture::new();
    f.put("mods/Rain.asi", &module("old"));
    let path = f.temp.path().join("Rain (2).zip");
    fs::write(
        &path,
        zip(&[("Rain.asi", &module("new")), ("tool.exe", b"MZ")]),
    )
    .unwrap();
    let before = f.tree();
    let report = describe(
        &f.base(),
        &f.config,
        prepare_file(&f.base(), &path).unwrap(),
    )
    .unwrap();
    assert_eq!(
        (
            report.name.as_str(),
            report.files[0].replaces,
            report.left.as_slice()
        ),
        ("Rain", true, &["tool.exe".to_owned()][..])
    );
    assert_eq!(f.tree(), before, "looking changes nothing");
    let prepared = {
        let mut pending = PENDING.lock().unwrap();
        let at = pending
            .iter()
            .position(|(t, _)| *t == report.token)
            .unwrap();
        pending.remove(at).1
    };
    install(&f.base(), &f.config, prepared).unwrap();
    assert_eq!(f.read("mods/Rain.asi").unwrap(), module("new"));
    // The file that was there by hand can come back.
    restore(&f.base(), &f.config, "file:rain.asi").unwrap();
    assert_eq!(f.read("mods/Rain.asi").unwrap(), module("old"));
}

#[test]
fn a_listed_release_file_brings_its_instructions_and_can_be_adopted_by_hand() {
    let f = Fixture::new();
    let (asi, helper) = (module("rain"), module("help"));
    let pack = zip(&[
        ("x/Rain.asi", &asi),
        ("x/Help.dll", &helper),
        ("x/notes.bin", b"n"),
    ]);
    let listing = serde_json::json!({"mods": [{
        "id": "rain", "name": "Rain", "author": "Ann", "homepage": "https://github.com/Ann/Rain", "kind": "mod", "claims": {"hotkeys": ["F10"]},
        "versions": [
            {"version": "1.0", "asset": {"url": "https://github.com/Ann/Rain/releases/download/v1/p.zip", "sha256": sha256(&pack), "size": pack.len()},
             "install": [{"from": "x/Rain.asi", "to": "{mods}/"}, {"from": "x/Help.dll", "to": "{mods}/"}]},
            {"version": "0.9", "asset": {"url": "https://github.com/Ann/Rain/releases/download/v0/Rain.asi", "sha256": sha256(&asi), "size": asi.len()},
             "install": [{"from": "Rain.asi", "to": "{mods}/"}]},
        ],
    }]});
    catalog::tests::keep(
        &f.base(),
        &[("aviary", serde_json::to_vec(&listing).unwrap())],
    );
    let path = f.temp.path().join("whatever.zip");
    fs::write(&path, &pack).unwrap();
    let prepared = prepare_file(&f.base(), &path).unwrap();
    assert_eq!(
        (
            prepared.id.as_str(),
            prepared.package.version.as_str(),
            prepared.files.len()
        ),
        ("rain", "1.0", 2)
    );

    // The same mod, put there by hand.
    let file = f.put("mods/Rain.asi", &asi);
    f.put("mods/Help.dll", b"another build");
    let view = f.view();
    assert_eq!(
        view.known[&file],
        Known {
            id: "rain".into(),
            name: "Rain".into(),
            version: "0.9".into()
        }
    );
    assert_eq!(
        view.clashes,
        [Clash {
            key: "F10".into(),
            mods: vec!["Cider".into(), "Rain".into()]
        }]
    );
    adopt(&f.base(), &f.config, &file).unwrap();
    let package = &load(&f.base()).unwrap()["rain"];
    assert_eq!(
        (
            package.version.as_str(),
            package.files.len(),
            package.from.as_str()
        ),
        ("0.9", 2, "")
    );
    assert_eq!(
        check(&f.base(), "rain").unwrap(),
        updates::Latest {
            tag: "1.0".into(),
            available: Some(true)
        }
    );
    assert!(f.view().known.is_empty() && adopt(&f.base(), &f.config, &file).is_err());
    install(&f.base(), &f.config, prepared).unwrap();
    assert_eq!(f.read("mods/Help.dll").unwrap(), helper);
    assert_eq!(check(&f.base(), "rain").unwrap().available, Some(false));
}

#[test]
fn points_out_mods_on_one_key_only_while_they_are_on() {
    let f = Fixture::new();
    for (name, key) in [("A", "F3"), ("B", "VK_F3"), ("C", "F4")] {
        f.put(&format!("mods/{name}.asi"), &module(name));
        f.put(
            &format!("mods/{name}.ini"),
            format!("menuKey = {key}").as_bytes(),
        );
    }
    assert_eq!(
        f.view().clashes,
        [Clash {
            key: "F3".into(),
            mods: vec!["A.asi".into(), "B.asi".into()]
        }]
    );
    set_enabled(&f.config, &f.root.join("mods/A.asi"), false).unwrap();
    assert!(f.view().clashes.is_empty());
}

#[test]
fn points_out_mods_on_a_key_of_cider_itself() {
    let mut f = Fixture::new();
    f.config.paths.data_dir = f.base().join("data");
    for key in ["F4", "F5", "F8", "F9", "F10", "F11"] {
        f.put(&format!("mods/{key}.asi"), &module(key));
        f.put(
            &format!("mods/{key}.ini"),
            format!("menuKey = {key}").as_bytes(),
        );
    }
    let shared = |f: &Fixture| f.view().clashes.into_iter().map(|c| c.key).collect::<Vec<_>>();
    assert_eq!(shared(&f), ["F10", "F5", "F8", "F9"]);
    // The keys the player chose count, not the usual ones.
    let changes = [("panel_key", "off"), ("menu_key", "f4")]
        .map(|(key, value)| (key.to_owned(), value.to_owned()));
    settings::save(&f.config.paths.data_dir, &changes.into()).unwrap();
    assert_eq!(shared(&f), ["F4", "F5", "F8"]);
}

/// The runner folder under another name, as after a move.
fn moved(f: &mut Fixture, to: &str) {
    let root = f.temp.path().join(to);
    fs::create_dir_all(root.parent().unwrap()).unwrap();
    fs::rename(&f.root, &root).unwrap();
    f.config.paths.larp_exe = root.join("cider.exe");
    f.root = root;
}

#[test]
fn mods_follow_when_the_folder_is_moved() {
    use super::super::moved::{follow, needed};
    let mut f = Fixture::new();
    f.put("mods/Rain.asi", b"mine");
    f.put("mods/By hand.asi", &module("hand"));
    f.install("v1", &[("mods/Rain.asi", &module("1"))]).unwrap();
    f.install("v2", &[("mods/Rain.asi", &module("2"))]).unwrap();
    let hand = f.root.join("mods/By hand.asi");
    updates::save(
        &f.base(),
        &[(
            hand,
            updates::Source {
                repo: "Ann/Hand".into(),
                version: "v1".into(),
            },
        )]
        .into(),
    )
    .unwrap();
    profiles::edit(
        &f.base(),
        f.config.clone(),
        profiles::Action::Create("Other".into()),
    )
    .unwrap();
    assert!(!needed(&f.base(), &f.config), "nothing moved yet");

    // Twice, and the second time to another depth.
    for to in ["games/mods/Cider", "elsewhere"] {
        moved(&mut f, to);
        assert!(needed(&f.base(), &f.config));
        let files = f.tree();
        follow(&f.base(), &f.config).unwrap();
        assert!(!needed(&f.base(), &f.config));
        assert_eq!(f.tree(), files, "only records change");
        assert_eq!(f.view().packages[0].files.len(), 1, "it has its switch");
    }
    profiles::edit(
        &f.base(),
        f.config.clone(),
        profiles::Action::Select("Default".into()),
    )
    .unwrap();
    assert_eq!(f.read("mods/Rain.asi").unwrap(), module("2"), "on again");
    let sources = updates::load(&f.base()).unwrap();
    assert!(sources.contains_key(&f.root.join("mods/By hand.asi")));

    f.toggle(false).unwrap();
    assert!(f.read("mods/Rain.asi").is_none());
    restore(&f.base(), &f.config, "rain").unwrap();
    f.toggle(true).unwrap();
    assert_eq!(f.read("mods/Rain.asi").unwrap(), module("1"));
    let removed = remove(&f.base(), &f.config, "rain").unwrap();
    assert_eq!((removed.kept, removed.returned), (0, 1));
    assert_eq!(f.read("mods/Rain.asi").unwrap(), b"mine");
}

#[test]
fn records_of_a_cider_that_is_still_there_stay() {
    use super::super::moved::{follow, needed};
    let mut f = Fixture::new();
    let files = [("mods/Rain.asi", &module("1")[..])];
    f.install("v1", &files).unwrap();
    let before = load(&f.base()).unwrap();
    // A second Cider with the same mod in it.
    let first = std::mem::replace(&mut f.root, f.temp.path().join("second"));
    f.config.paths.larp_exe = f.root.join("cider.exe");
    f.put("cider.exe", b"");
    f.put("mods/Rain.asi", &module("1"));
    assert!(!needed(&f.base(), &f.config));
    follow(&f.base(), &f.config).unwrap();
    assert!(load(&f.base()).unwrap() == before);
    // And one without the mod, once the first is gone.
    fs::remove_dir_all(&first).unwrap();
    fs::remove_file(f.root.join("mods/Rain.asi")).unwrap();
    assert!(!needed(&f.base(), &f.config));
}

#[test]
fn a_newer_package_from_a_file_with_another_name_is_an_update() {
    let f = Fixture::new();
    f.vise();
    let add = |file: &str, id: &str, text: &str| -> Result<String> {
        let path = f.temp.path().join(file);
        let manifest = format!("{{\"id\":\"{id}\"}}");
        fs::write(
            &path,
            zip(&[
                ("x/vise.mod.json", manifest.as_bytes()),
                ("x/main.luau", text.as_bytes()),
            ]),
        )?;
        let prepared = prepare_file(&f.base(), &path)?;
        let id = prepared.id.clone();
        install(&f.base(), &f.config, prepared)?;
        Ok(id)
    };
    assert_eq!(add("shop-1.2.zip", "Shop", "one").unwrap(), "file:packages/shop");
    assert_eq!(add("shop-1.3.zip", "Shop", "two").unwrap(), "file:packages/shop");
    assert_eq!(f.read("packages/Shop/main.luau").unwrap(), b"two");
    assert_eq!(add("shop-1.3b.zip", "Bank", "b").unwrap(), "file:packages/bank");
    // One that an older Cider recorded under the name of its download.
    let mut all = load(&f.base()).unwrap();
    let old = all.remove("file:packages/shop").unwrap();
    all.insert("file:shop-1.3".into(), old);
    save(&f.base(), &all).unwrap();
    assert_eq!(add("shop-1.4.zip", "Shop", "three").unwrap(), "file:shop-1.3");
    assert_eq!(f.read("packages/Shop/main.luau").unwrap(), b"three");
    assert_eq!(load(&f.base()).unwrap().len(), 2);
}

#[test]
fn says_which_files_the_player_changed_before_an_update() {
    let f = Fixture::new();
    f.vise();
    let files = |text: &'static str| {
        [
            ("scripts/a.luau", text.as_bytes()),
            ("scripts/b.luau", text.as_bytes()),
            ("scripts/a.ini", text.as_bytes()),
        ]
    };
    f.install("v1", &files("one")).unwrap();
    f.put("scripts/a.luau", b"my own edit");
    f.put("scripts/a.ini", b"my own settings");
    let report = describe(&f.base(), &f.config, f.prepared("v2", &files("two"))).unwrap();
    let edited: Vec<_> = report
        .files
        .iter()
        .map(|file| (file.name.as_str(), file.edited))
        .collect();
    assert_eq!(edited, [("scripts/a.luau", true), ("scripts/b.luau", false)]);
}

#[test]
fn chooses_the_release_file_made_for_this_project() {
    let assets = |names: &[&str]| {
        names
            .iter()
            .map(|n| releases::Asset::new(n, 1, "", ""))
            .collect::<Vec<_>>()
    };
    for (names, expected) in [
        (
            &["m-larp.zip", "m-vodka.zip", "m-victory.zip"][..],
            Some("m-vodka.zip"),
        ),
        (&["m.asi", "m.zip", "m-source.zip"], Some("m.zip")),
        (&["m.zip", "m-hotfix.zip"], Some("m.zip")),
        (&["m-1.zip", "m-2.zip"], Some("m-1.zip")),
        (&["setup.exe", "m-linux.zip", "notes.txt"], None),
        // Words inside other words say nothing.
        (&["Resource-Pack.zip"], Some("Resource-Pack.zip")),
        (&["ResourceManager.asi"], Some("ResourceManager.asi")),
        (&["BetterDispatch.zip", "extras.asi"], Some("BetterDispatch.zip")),
        (&["sourcecode.zip", "RainSource.zip", "Rain_Symbols.zip"], None),
        (&["RainPatch.zip", "Rain.asi"], Some("Rain.asi")),
        (&["rain-UPDATE.zip", "Rain.asi"], Some("Rain.asi")),
    ] {
        assert_eq!(
            best(&assets(names)).map(|a| a.name.as_str()),
            expected,
            "{names:?}"
        );
    }
    assert_eq!(
        (unnumbered("Rain (2).asi"), unnumbered("Rain (HD).asi")),
        ("Rain.asi".into(), "Rain (HD).asi".into())
    );
}

/// Get one real mod and place it in a temporary folder. Downloads from GitHub, so it only
/// runs when asked: `CIDER_TEST_MOD=<id> cargo test real_mod -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_mod() {
    let f = Fixture::new();
    catalog::update(&f.base(), false).unwrap();
    let id = std::env::var("CIDER_TEST_MOD").unwrap();
    let report = describe(
        &f.base(),
        &f.config,
        prepare(&f.base(), &id, &|_, _| ()).unwrap(),
    )
    .unwrap();
    println!("{report:#?}");
    let (_, prepared) = PENDING.lock().unwrap().pop().unwrap();
    install(&f.base(), &f.config, prepared).unwrap();
    f.tree()
        .into_keys()
        .for_each(|p| println!("{}", p.strip_prefix(&f.root).unwrap().display()));
}
