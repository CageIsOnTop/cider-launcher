use super::super::{archive::tests::zip, place::tests::module};
use super::*;

struct Fixture {
    temp: tempfile::TempDir,
    config: Config,
    mods: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("runner");
        let mods = root.join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::create_dir(temp.path().join("base")).unwrap();
        let mut config = Config::default();
        config.paths.larp_exe = root.join("cider.exe");
        fs::write(&config.paths.larp_exe, []).unwrap();
        Self { temp, config, mods }
    }
    fn base(&self) -> PathBuf {
        self.temp.path().join("base")
    }
    /// Put a mod in the folder and link it, as the player would.
    fn placed(&self, name: &str, tail: &str) -> PathBuf {
        fs::write(self.mods.join(name), module(tail)).unwrap();
        self.link(name, "v1")
    }
    fn link(&self, name: &str, version: &str) -> PathBuf {
        let key = self.mods.join(name);
        let source = Source {
            repo: "a/b".into(),
            version: version.into(),
        };
        updates::save(&self.base(), &[(key.clone(), source)].into()).unwrap();
        key
    }
    fn origin(&self, path: &Path) -> Origin {
        updates::list_with_sources(&self.base(), &self.config).origins[path].clone()
    }
    fn fetched(&self, name: &str, tag: &str, files: Vec<File>) -> Fetched {
        let key = self.mods.join(name);
        Fetched {
            source: updates::load(&self.base()).unwrap()[&key].clone(),
            key,
            tag: tag.into(),
            files,
        }
    }
}

fn file(name: &str, bytes: Vec<u8>) -> File {
    File {
        name: name.into(),
        bytes,
    }
}

#[test]
fn refuses_what_it_cannot_place_or_recognise() {
    let good = module("");
    for (name, bytes) in [
        ("a.zip", zip(&[("x.asi", &good), ("data/world.rpf", b"x")])),
        ("b.zip", zip(&[("x.asi", &good), ("setup.exe", &good)])),
        ("c.zip", zip(&[("x.asi", &good), ("other/y.asi", &good)])),
        ("d.zip", zip(&[("v1/x.asi", &good), ("v2/x.asi", &good)])),
        ("e.zip", zip(&[("../x.asi", &good)])),
        ("f.zip", zip(&[("readme.txt", b"only words")])),
        ("g.zip", b"not a zip".to_vec()),
        ("h.zip", zip(&[("kernel32.dll", &good)])),
        ("i.asi", b"<html>Sign in</html>".to_vec()),
        ("j.asi", b"MZ".to_vec()),
        ("k.exe", good.clone()),
    ] {
        assert!(unpack(name, bytes).is_err(), "{name}");
    }
    let files = unpack(
        "p.zip",
        zip(&[
            ("Pack/One.ini", b"a"),
            ("Pack/One.asi", &good),
            ("README.md", b"b"),
        ]),
    )
    .unwrap();
    assert_eq!(
        files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(),
        ["One.asi", "One.ini"]
    );
}

#[test]
fn an_update_keeps_the_switch_and_can_be_swapped_back_and_forth() {
    let f = Fixture::new();
    let key = f.placed("One.asi", "old");
    let parked = super::super::set_enabled(&f.config, &key, false).unwrap();
    let files = vec![
        file("One.asi", module("new")),
        file("Helper.dll", module("h")),
    ];
    update(
        &f.base(),
        &f.config,
        &parked,
        f.fetched("One.asi", "v2", files),
    )
    .unwrap();
    assert!(!key.exists());
    assert_eq!(fs::read(&parked).unwrap(), module("new"));
    assert!(
        f.mods.join("Helper.dll.disabled").exists(),
        "new parts follow a mod that is off"
    );
    let version = || updates::load(&f.base()).unwrap()[&key].version.clone();
    let origin = f.origin(&parked);
    assert_eq!(
        (version().as_str(), origin.from.as_str(), origin.page),
        ("v2", "github.com", true)
    );
    assert_eq!(origin.previous.as_deref(), Some("v1"));

    restore(&f.base(), &f.config, &parked).unwrap();
    assert_eq!(fs::read(&parked).unwrap(), module("old"));
    assert_eq!(
        (version().as_str(), f.origin(&parked).previous.as_deref()),
        ("v1", Some("v2"))
    );
    restore(&f.base(), &f.config, &parked).unwrap();
    assert_eq!(
        (fs::read(&parked).unwrap(), version().as_str()),
        (module("new"), "v2")
    );

    // An identical file under a newer tag only moves the version.
    update(
        &f.base(),
        &f.config,
        &parked,
        f.fetched("One.asi", "v3", vec![file("One.asi", module("new"))]),
    )
    .unwrap();
    assert_eq!(
        (version().as_str(), f.origin(&parked).previous.as_deref()),
        ("v3", Some("v1"))
    );
}

#[test]
fn a_changed_link_or_broken_backup_leaves_the_mod_alone() {
    let f = Fixture::new();
    let key = f.placed("One.asi", "old");
    let fetched = f.fetched("One.asi", "v2", vec![file("One.asi", module("new"))]);
    f.link("One.asi", "v1.5");
    assert!(update(&f.base(), &f.config, &key, fetched).is_err());
    assert_eq!(fs::read(&key).unwrap(), module("old"));
    assert!(
        restore(&f.base(), &f.config, &key).is_err(),
        "nothing was kept yet"
    );

    let fetched = f.fetched("One.asi", "v2", vec![file("One.asi", module("new"))]);
    update(&f.base(), &f.config, &key, fetched).unwrap();
    let kept = load(&f.base()).unwrap()[&key].previous.clone().unwrap();
    fs::write(f.base().join(BACKUPS).join(kept.file), b"damaged").unwrap();
    assert!(restore(&f.base(), &f.config, &key).is_err());
    assert_eq!(fs::read(&key).unwrap(), module("new"));
}

#[test]
fn a_failed_write_puts_every_file_back() {
    let f = Fixture::new();
    let key = f.placed("One.asi", "old");
    let change = |path: PathBuf, old: Option<Vec<u8>>| Change {
        key: path.clone(),
        path,
        old,
        new: module("new"),
    };
    let changes = vec![
        change(key.clone(), Some(module("old"))),
        change(f.mods.join("Added.asi"), None),
        // Inside a file, so it can never be written.
        change(key.join("x.asi"), None),
    ];
    assert!(apply(&f.base(), changes, Default::default(), None).is_err());
    assert_eq!(fs::read(&key).unwrap(), module("old"));
    assert!(!f.mods.join("Added.asi").exists());
    assert!(!f.base().join(REGISTRY).exists());
}

#[test]
fn a_second_copy_is_never_added_beside_a_conflict() {
    let f = Fixture::new();
    let key = f.placed("Main.asi", "a");
    fs::write(f.mods.join("One.asi"), module("a")).unwrap();
    fs::write(f.mods.join("One.asi.off"), module("b")).unwrap();
    let files = vec![file("Main.asi", module("n")), file("One.asi", module("c"))];
    assert!(
        update(
            &f.base(),
            &f.config,
            &key,
            f.fetched("Main.asi", "v2", files)
        )
        .is_err()
    );
    assert_eq!(
        (
            fs::read_dir(&f.mods).unwrap().count(),
            fs::read(&key).unwrap()
        ),
        (3, module("a"))
    );
}

#[test]
fn reads_the_site_a_browser_noted() {
    let page = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://www.example.com/mods/1\r\nHostUrl=https://cdn.example.net/x.zip\r\n";
    assert_eq!(
        marked(page),
        (
            "example.com".into(),
            "https://www.example.com/mods/1".into()
        )
    );
    assert_eq!(
        marked("HostUrl=https://cdn.example.net/x.zip?key=secret"),
        ("cdn.example.net".into(), String::new())
    );
    for none in [
        "",
        "[ZoneTransfer]\nZoneId=3",
        "HostUrl=about:internet",
        "ReferrerUrl=C:\\Downloads\\x.zip",
        "HostUrl=http://x.com/a",
    ] {
        assert_eq!(marked(none), Default::default(), "{none}");
    }
}

#[test]
fn picks_the_file_with_the_same_name_or_the_only_zip() {
    let assets = |names: &[&str]| -> Vec<releases::Asset> {
        let list: Vec<_> = names.iter()
            .map(|n| serde_json::json!({"name": n, "size": 1, "browser_download_url": "https://github.com/x"}))
            .collect();
        serde_json::from_value(list.into()).unwrap()
    };
    assert_eq!(
        pick(&assets(&["one.zip", "ONE.asi"]), "One.asi")
            .unwrap()
            .name,
        "ONE.asi"
    );
    assert_eq!(
        pick(&assets(&["notes.txt", "pack.zip"]), "One.asi")
            .unwrap()
            .name,
        "pack.zip"
    );
    assert!(pick(&assets(&["a.zip", "b.zip"]), "One.asi").is_err());
    assert!(pick(&assets(&["Two.asi"]), "One.asi").is_err());
}
