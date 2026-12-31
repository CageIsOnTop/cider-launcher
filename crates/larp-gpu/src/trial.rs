//! `LARP_TRIAL_FOLLOW=<file>`: speedups another program turns off and on while
//! the game runs, to compare them in one scene. For diagnosis only.
//!
//! The file names the ones that are off now: `carriers`, `uploads`,
//! `unchanged`. It is looked at four times a second. Only a speedup its own
//! switch turned on (`LARP_CARRIERS`, `LARP_PRELUDE_UPLOADS`,
//! `LARP_UNLOCK_SKIP_UNCHANGED`) can go off and on again.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering::Relaxed};

const NAMES: [&str; 3] = ["carriers", "uploads", "unchanged"];
const CARRIERS: u8 = 1;
const UPLOADS: u8 = 2;
const UNCHANGED: u8 = 4;
const EVERY_MS: u64 = 250;

/// Those the file names, a bit each.
static OFF: AtomicU8 = AtomicU8::new(0);
/// [`UPLOADS`], as the submission being prepared took it ([`submission`]).
static UPLOADS_OFF: AtomicBool = AtomicBool::new(false);

fn path() -> Option<&'static PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| std::env::var_os("LARP_TRIAL_FOLLOW").filter(|p| !p.is_empty()).map(PathBuf::from)).as_ref()
}

fn named(text: &str) -> u8 {
    let has = |name: &str| text.split_whitespace().any(|word| word == name);
    NAMES.iter().enumerate().map(|(i, name)| u8::from(has(name)) << i).sum()
}

/// A frame the title presented.
pub(crate) fn frame() {
    let Some(path) = path() else { return };
    static LOOKED: AtomicU64 = AtomicU64::new(0);
    static BEGAN: OnceLock<std::time::Instant> = OnceLock::new();
    let now = BEGAN.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + EVERY_MS;
    let last = LOOKED.load(Relaxed);
    if now - last.min(now) < EVERY_MS || LOOKED.compare_exchange(last, now, Relaxed, Relaxed).is_err() {
        return;
    }
    // Not there, or being replaced: as it was.
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let off = named(&text);
    if OFF.swap(off, Relaxed) != off {
        let state = if off == 0 { "on" } else { "off" };
        tracing::info!("trial: given to the layer: speedups={state} (off: {})", text.trim());
    }
}

/// A submission begins, its lock held: where its uploads go stays the same
/// until it is sent. An upload that took the other way halfway could reach the
/// card before one it follows.
pub(crate) fn submission() {
    UPLOADS_OFF.store(OFF.load(Relaxed) & UPLOADS != 0, Relaxed);
}

pub(crate) fn uploads_off() -> bool {
    UPLOADS_OFF.load(Relaxed)
}

pub(crate) fn carriers_off() -> bool {
    OFF.load(Relaxed) & CARRIERS != 0
}

pub(crate) fn unchanged_off() -> bool {
    OFF.load(Relaxed) & UNCHANGED != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_names_what_is_off() {
        assert_eq!(named(""), 0);
        assert_eq!(named("carriers\n"), CARRIERS);
        assert_eq!(named("unchanged uploads"), UPLOADS | UNCHANGED);
        assert_eq!(named("carriers uploads unchanged"), CARRIERS | UPLOADS | UNCHANGED);
        assert_eq!(named("carrier other"), 0);
    }

    #[test]
    fn nothing_is_off_without_a_file() {
        assert!(!carriers_off() && !uploads_off() && !unchanged_off());
    }
}
