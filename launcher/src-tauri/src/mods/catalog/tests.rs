use super::*;

fn asset(file: &str, sha: char) -> serde_json::Value {
    // Only Rain has a repository to itself.
    let repo = if "abc".contains(sha) { "Pack" } else { "Many" };
    serde_json::json!({"url": format!("https://github.com/Ann/{repo}/releases/download/v1/{file}"), "sha256": String::from(sha).repeat(64), "size": 7})
}

pub fn aviary_list() -> Vec<u8> {
    let version = |v: &str, sha: char, extra: serde_json::Value| {
        let mut base = serde_json::json!({
            "version": v, "released": format!("2026-12-0{}", v.len()), "asset": asset("pack.zip", sha),
            "install": [{"from": "x/Rain.asi", "to": "{exe}/plugins/"}, {"from": "x/data/**", "to": "{exe}/plugins/data/"}],
            "keep_on_update": ["{exe}/plugins/rain.txt"], "changelog": {"en": format!("Notes {v}")},
        });
        base.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        base
    };
    let none = || serde_json::json!({});
    serde_json::to_vec(&serde_json::json!({"mods": [
        {"id": "rain", "name": "Rain", "author": "Ann", "homepage": "https://github.com/Ann/Pack", "kind": "mod", "category": ["gameplay", "camera"],
         "summary": {"en": "Better rain."}, "claims": {"hotkeys": ["F6"]}, "requires": [{"id": "vise"}], "stars": 3, "downloads": 9,
         "images": ["https://raw.githubusercontent.com/a.png", "http://raw.githubusercontent.com/b.png", "https://tracker.example/c.png"],
         "versions": [version("1.9.0", 'a', none()), version("1.10.0", 'b', none()), version("2.0.0", 'c', serde_json::json!({"available": false}))]},
        {"id": "steps", "name": "Steps", "kind": "mod", "homepage": "",
         "versions": [version("1.0", 'd', serde_json::json!({"installer": {"steps": []}}))]},
        {"id": "vise", "name": "VISE", "kind": "framework", "versions": [version("1.0", 'e', none())]},
        {"id": "plus", "name": "GTA+ Unlocker", "kind": "mod", "versions": [version("1.0", 'f', none())]},
        {"id": "../bad", "name": "Bad", "kind": "mod", "versions": [version("1.0", 'f', none())]},
        {"id": "empty", "name": "Empty", "kind": "mod", "versions": []},
    ]})).unwrap()
}

fn portwatch_list() -> Vec<u8> {
    let entry = |id: &str, name: &str, repo: &str, category: &str, more: serde_json::Value| {
        let mut base = serde_json::json!({"id": id, "name": name, "repo": repo, "category": category, "works": [{"yes": 3, "n": 4}, {"yes": 1, "n": 1}],
            "gh": {"description": "Cars &amp; more", "image": "https://github.com/i.png", "stars": 5, "release": {"tag": "v3", "at": "2026-12-20"}}});
        base.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        base
    };
    let none = || serde_json::json!({});
    serde_json::to_vec(&serde_json::json!({"mods": [
        entry("1", "Rain", "ann/pack", "other", none()),
        entry("2", "Drift cars", "Bob/Cars", "other", none()),
        entry("3", "Port", "Bob/Port", "launchers", none()),
        entry("4", "Best mod manager", "Bob/Manager", "other", none()),
        entry("5", "Hidden", "Bob/Hidden", "other", serde_json::json!({"hidden": "why"})),
        entry("6", "Lab", "Bob/Lab", "hooks", serde_json::json!({"forge": "gitlab"})),
        entry("7", "Rocket launcher", "Bob/Rocket", "fun", none()),
        entry("8", "Free GTA+", "Bob/Plus", "fun", none()),
    ]}))
    .unwrap()
}

fn github_list() -> Vec<u8> {
    // The third tag is used for projects that have nothing to do with the game.
    let repo = |name: &str, about: &str, archived: bool| {
        serde_json::json!({
        "full_name": name, "name": name.split('/').next_back(), "description": about, "stargazers_count": 1, "archived": archived, "topics": ["vise", "gta"]})
    };
    serde_json::to_vec(&serde_json::json!({"items": [
        repo("bob/cars", "GTA VI cars", false), repo("Cy/night-sky", "A GTA VI sky", false), repo("Cy/other", "For another game", false),
        repo("Cy/old", "GTA VI", true), repo("Cy/mod-template", "GTA VI", false),
    ]})).unwrap()
}

/// Lists as they lie on disk, read just now.
pub fn keep(base: &Path, lists: &[(&str, Vec<u8>)]) {
    let dir = base.join(FOLDER);
    std::fs::create_dir_all(&dir).unwrap();
    for (id, bytes) in lists {
        std::fs::write(dir.join(format!("{id}.json")), bytes).unwrap();
        std::fs::write(
            dir.join(format!("{id}.stamp.json")),
            format!("{{\"at\":{},\"signed\":true}}", now()),
        )
        .unwrap();
    }
}

#[test]
fn merges_three_lists_and_leaves_out_what_is_not_a_mod() {
    let dir = tempfile::tempdir().unwrap();
    keep(
        dir.path(),
        &[
            ("aviary", aviary_list()),
            ("portwatch", portwatch_list()),
            ("github", github_list()),
        ],
    );
    // Fresh lists are not asked for again, also when the player presses Refresh twice.
    let catalog = update(dir.path(), true).unwrap();
    let ids: Vec<_> = catalog
        .mods
        .iter()
        .map(|m| (m.id.as_str(), m.kind))
        .collect();
    assert_eq!(
        ids,
        [
            ("rain", "graphics"),
            ("steps", "gameplay"),
            ("vise", "loaders"),
            ("github.com:bob/cars", "vehicles"),
            ("gitlab.com:bob/lab", "loaders"),
            ("github.com:bob/rocket", "gameplay"),
            ("github.com:cy/night-sky", "graphics"),
        ]
    );
    assert_eq!(
        catalog
            .sites
            .iter()
            .map(|s| (s.count, s.error.is_none()))
            .collect::<Vec<_>>(),
        [(3, true), (4, true), (2, true)],
        "a mod on two sites counts for both"
    );
    let sites = |id: &str| catalog.find(id).unwrap().sites.clone();
    assert_eq!(sites("rain"), ["aviary", "portwatch"]);
    assert_eq!(sites("github.com:bob/cars"), ["portwatch", "github"]);
    assert_eq!(sites("github.com:cy/night-sky"), ["github"]);

    let rain = catalog.find("rain").unwrap();
    let direct = rain.direct.as_ref().unwrap();
    assert_eq!(
        (
            rain.version.as_str(),
            direct.version.as_str(),
            direct.repo.as_str()
        ),
        ("1.10.0", "1.10.0", "Ann/Pack")
    );
    assert_eq!(
        rain.images,
        ["https://raw.githubusercontent.com/a.png"],
        "only https and known hosts"
    );
    assert_eq!((rain.tested.yes, rain.tested.all, rain.ready), (4, 5, true));
    assert_eq!(
        (rain.needs.as_slice(), rain.text.changes.as_str()),
        (&["vise".to_owned()][..], "Notes 1.10.0")
    );
    assert!(
        !catalog.find("steps").unwrap().ready,
        "it needs steps that Cider does not take"
    );
    let lab = catalog.find("gitlab.com:bob/lab").unwrap();
    assert_eq!(
        (lab.ready, lab.repo.as_str(), lab.about.as_str()),
        (false, "", "Cars & more")
    );

    assert_eq!(
        catalog.named("RAIN.asi").map(|m| m.id.as_str()),
        None,
        "two mods bring this name"
    );
    assert_eq!(
        catalog
            .exact(&"A".repeat(64))
            .map(|(m, d)| (m.id.as_str(), d.version.as_str())),
        Some(("rain", "1.9.0"))
    );
    assert!(catalog.exact(&"9".repeat(64)).is_none());
}

#[test]
fn a_mod_with_nothing_to_add_is_offered_again_with_its_next_release() {
    let dir = tempfile::tempdir().unwrap();
    let (aviary, portwatch) = (aviary_list(), portwatch_list());
    keep(dir.path(), &[("aviary", aviary), ("portwatch", portwatch.clone())]);
    let id = "github.com:bob/cars";
    let ready = |id: &str| cached(dir.path()).find(id).unwrap().ready;
    assert!(ready(id) && ready("rain"));
    nothing_in(dir.path(), id);
    nothing_in(dir.path(), "rain");
    nothing_in(dir.path(), "no such mod");
    assert!(!ready(id));
    assert!(ready("rain"), "its list says how to add it");

    let newer = String::from_utf8(portwatch).unwrap().replace("\"v3\"", "\"v4\"");
    keep(dir.path(), &[("portwatch", newer.into_bytes())]);
    *CURRENT.lock().unwrap() = None;
    assert!(ready(id));
}

#[test]
fn a_missing_or_damaged_list_does_not_hide_the_others() {
    let dir = tempfile::tempdir().unwrap();
    keep(
        dir.path(),
        &[
            ("aviary", b"<html>".to_vec()),
            ("portwatch", portwatch_list()),
        ],
    );
    let catalog = cached(dir.path());
    let sites: Vec<_> = catalog
        .sites
        .iter()
        .map(|s| (s.id, s.count, s.at > 0, s.error.is_some()))
        .collect();
    assert_eq!(
        sites,
        [
            ("aviary", 0, true, true),
            ("portwatch", 4, true, false),
            ("github", 0, false, false)
        ]
    );
}

#[test]
fn only_a_list_that_aviary_signed_is_used() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let pair = |seed: u8| Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap();
    let (list, ours) = (aviary_list(), pair(1));
    let key = STANDARD.encode(ours.public_key());
    let sign = |by: &Ed25519KeyPair| STANDARD.encode(by.sign(&list)) + "\n";
    assert!(genuine(&key, &list, sign(&ours).as_bytes()));
    assert!(!genuine(&key, &list[1..], sign(&ours).as_bytes()));
    assert!(!genuine(&key, &list, sign(&pair(2)).as_bytes()));
    assert!(!genuine(AVIARY_KEY, &list, sign(&ours).as_bytes()));
    for bad in [&b""[..], b"<html>", &[0; 64]] {
        assert!(!genuine(&key, &list, bad));
    }

    // One that an older Cider kept was never checked.
    let dir = tempfile::tempdir().unwrap();
    keep(dir.path(), &[("aviary", list)]);
    assert!(build(&dir.path().join(FOLDER), HashMap::new()).find("rain").is_some());
    std::fs::write(
        dir.path().join(FOLDER).join("aviary.stamp.json"),
        format!("{{\"at\":{}}}", now()),
    )
    .unwrap();
    assert!(build(&dir.path().join(FOLDER), HashMap::new()).find("rain").is_none());
}

/// The real lists. Needs the internet: `cargo test real_lists -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_lists() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = update(dir.path(), false).unwrap();
    let mut kinds: std::collections::BTreeMap<_, usize> = Default::default();
    catalog
        .mods
        .iter()
        .for_each(|m| *kinds.entry(m.kind).or_default() += 1);
    println!("{:?}\n{kinds:?}", catalog.sites);
    println!(
        "{} of {} can be added",
        catalog.mods.iter().filter(|m| m.ready).count(),
        catalog.mods.len()
    );
    assert!(catalog.sites.iter().all(|s| s.error.is_none()));
    assert!(catalog.mods.len() > 500);
    let vise = catalog.find("vise").unwrap();
    assert!(vise.ready && !text(vise, |_| true).about.is_empty());
    let other = catalog
        .mods
        .iter()
        .find(|m| m.site == "portwatch" && m.ready)
        .unwrap();
    println!("{}: {} characters", other.name, text(other, |_| true).about.len());
    if let Ok(out) = std::env::var("CIDER_LISTS_OUT") {
        std::fs::write(
            out,
            serde_json::to_vec(&serde_json::json!({"mods": catalog.mods, "sites": catalog.sites}))
                .unwrap(),
        )
        .unwrap();
    }
}
