//! `LARP_SETTINGS_FOLLOW=<file>`: settings another program changes while the
//! game runs, to measure what each costs in one scene. For diagnosis only.
//!
//! The file holds `key = value` lines, as settings.ini does. It is looked at
//! four times a second. A setting it names gets that value the way a change in
//! the menu does; one it no longer names goes back to the player's own. Nothing
//! is written to settings.ini. Left out, with a warning: options that wait for
//! the next start, options an environment variable fixes and the layer's own
//! but for frame pacing and Reflex.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use larp_game::settings::{Setting, Target, When};

use super::{Opt, QUEUED, ours, parse, state};

const EVERY: Duration = Duration::from_millis(250);

struct Seen {
    at: Option<Instant>,
    text: Option<String>,
}

static SEEN: Mutex<Seen> = Mutex::new(Seen { at: None, text: None });

fn path() -> Option<&'static PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| std::env::var_os("LARP_SETTINGS_FOLLOW").filter(|p| !p.is_empty()).map(PathBuf::from)).as_ref()
}

/// Queues what changed in the file, at a frame boundary of the title.
pub(super) fn poll() {
    let Some(path) = path() else { return };
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if seen.at.is_some_and(|at| at.elapsed() < EVERY) {
        return;
    }
    seen.at = Some(Instant::now());
    // Not there, or being replaced: as it was.
    let Ok(text) = std::fs::read_to_string(path) else { return };
    if seen.text.as_deref() == Some(&text) {
        return;
    }
    let mut guard = state();
    // Before the first apply the title's own values are not known.
    let Some(s) = guard.as_mut().filter(|s| s.applied.is_some()) else { return };
    if seen.text.is_none() {
        let own: Vec<_> = s.opts.iter()
            .filter(|o| o.def.target.in_block())
            .filter_map(|o| Some(format!("{}={}", o.def.key, o.number(o.title?))))
            .collect();
        tracing::info!("settings: followed from a file; the title's own values: {}", own.join(", "));
    }
    let live = s.live;
    let (queued, layer) = take(&mut s.opts, live, &text);
    if queued {
        QUEUED.store(true, Ordering::Release);
    }
    for (def, value) in layer {
        ours(def, value);
        tracing::info!("settings: followed, given to the layer: {}={}", def.key, value.map_or("default".into(), |v| v.to_string()));
    }
    seen.text = Some(text);
}

/// Whether a followed line may change `o` now.
fn followed(o: &Opt, live: bool) -> bool {
    (o.def.target.in_block() || matches!(o.def.target, Target::FramePacing | Target::Reflex))
        && o.env.is_none()
        && !matches!(o.when(live), When::Start(_))
}

/// Queues the difference between what runs and what `text` asks for. Whether
/// the title has any of it to take, and what the layer has to.
fn take(opts: &mut [Opt], live: bool, text: &str) -> (bool, Vec<(&'static Setting, Option<f64>)>) {
    let mut asked = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with([';', '#', '['])) {
        let found = line.split_once('=').and_then(|(key, value)| {
            let o = opts.iter().find(|o| o.def.key == key.trim())?;
            Some((o.def.key, parse(o.def, value.trim()).filter(|_| followed(o, live))?))
        });
        match found {
            Some(pick) => asked.push(pick),
            None => tracing::warn!("settings: a followed line was left out: {line}"),
        }
    }
    let (mut changed, mut layer) = (false, Vec::new());
    for o in opts.iter_mut() {
        if !followed(o, live) {
            continue;
        }
        let pick = asked.iter().rev().find(|(key, _)| *key == o.def.key).map_or(o.wanted, |&(_, pick)| pick);
        if o.queued.unwrap_or(o.running) == pick {
            continue;
        }
        if o.def.target.in_block() {
            o.queued = Some(pick);
            changed = true;
        } else {
            o.running = pick;
            layer.push((o.def, pick.map(|i| o.def.choices[i].value)));
        }
    }
    (changed, layer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{file, options};

    #[test]
    fn a_followed_setting_is_queued_and_goes_back_to_the_players_own() {
        let text = "[untested]\nvolumetrics_quality = medium\n";
        let mut opts = options(std::path::Path::new("none.ini"), &file::File::parse(text));
        let queued = |opts: &mut Vec<Opt>| -> Vec<(&'static str, Option<&'static str>)> {
            opts.iter_mut().filter_map(|o| {
                let pick = o.queued.take()?;
                o.running = pick;
                Some((o.def.key, pick.map(|i| o.def.choices[i].text)))
            }).collect()
        };
        // The title's part alone.
        let asks = |opts: &mut Vec<Opt>, text: &str| {
            let (changed, layer) = take(opts, true, text);
            assert!(layer.is_empty());
            changed
        };
        assert!(!asks(&mut opts, ""), "nothing asked, nothing changes");
        assert!(asks(&mut opts, "volumetrics_quality = low\nlighting_quality=low\n"));
        let mut first = queued(&mut opts);
        first.sort();
        assert_eq!(first, [("lighting_quality", Some("low")), ("volumetrics_quality", Some("low"))]);
        assert!(!asks(&mut opts, "volumetrics_quality = low\nlighting_quality=low\n"));
        assert!(asks(&mut opts, "lighting_quality = low\n"));
        assert_eq!(queued(&mut opts), [("volumetrics_quality", Some("medium"))]);
        assert!(asks(&mut opts, ""));
        assert_eq!(queued(&mut opts), [("lighting_quality", None)]);
        // A crash was reported for reflections during play; the others are no settings or no values.
        assert!(!asks(&mut opts, "reflection_quality = low\nnothing = 1\nlighting_quality = 77\nwords\n"));
    }

    #[test]
    fn pacing_and_reflex_go_to_the_layer_at_once_and_come_back() {
        let mut opts = options(std::path::Path::new("none.ini"), &file::File::parse("[picture]\nreflex = off\n"));
        let mut asks = |text: &str| {
            let (changed, layer) = take(&mut opts, true, text);
            assert!(!changed, "nothing for the title");
            layer.into_iter().map(|(def, value)| (def.key, value)).collect::<Vec<_>>()
        };
        assert_eq!(asks(""), []);
        assert_eq!(asks("frame_pacing = off\n"), [("frame_pacing", Some(0.0))]);
        assert_eq!(asks("frame_pacing = off\n"), []);
        let mut both = asks("reflex = on\n");
        both.sort_by_key(|(key, _)| *key);
        assert_eq!(both, [("frame_pacing", None), ("reflex", Some(1.0))]);
        assert_eq!(asks(""), [("reflex", Some(0.0))]);
        // Another of the layer's options stays as it is.
        assert_eq!(asks("upscaler_mode = performance\n"), []);
    }
}
