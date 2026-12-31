//! `LARP_CARD_TIMES`: what the layer's own card work is made of. The times
//! (`crate::cardzones`) say what a kind of work costs; this says which
//! textures and structures it is done for, how often, and how often an
//! upload's bytes are those the last one sent. For diagnosis only.

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Mutex;

#[derive(Default)]
struct Row {
    times: u64,
    bytes: u64,
    /// Same bytes as the last of its thing, and of those the ones with no
    /// list writing the thing between.
    same: u64,
    untouched: u64,
}

struct Last {
    hash: blake3::Hash,
    wrote: bool,
}

#[derive(Default)]
struct Work {
    rows: HashMap<(&'static str, String), Row>,
    /// By host texture. An address may be used again: then the bytes
    /// differ, or are truly the same.
    last: HashMap<usize, Last>,
}

impl Work {
    fn did(&mut self, kind: &'static str, what: String, bytes: u64, sent: Option<(usize, blake3::Hash)>) {
        let row = self.rows.entry((kind, what)).or_default();
        row.times += 1;
        row.bytes += bytes;
        let Some((key, hash)) = sent else { return };
        if let Some(before) = self.last.insert(key, Last { hash, wrote: false })
            && before.hash == hash
        {
            row.same += 1;
            row.untouched += u64::from(!before.wrote);
        }
    }

    fn lines(&mut self, frames: f64) -> String {
        let mut rows: Vec<_> = self.rows.drain().collect();
        rows.sort_by(|a, b| (a.0.0, b.1.bytes, b.1.times, &a.0.1).cmp(&(b.0.0, a.1.bytes, a.1.times, &b.0.1)));
        let mut out = String::new();
        // Each kind has its own share of the line: one with many things
        // must not push another out.
        let (mut of, mut shown) = ("", 0);
        for ((kind, what), r) in &rows {
            if of != *kind {
                (of, shown) = (kind, 0);
                let all = rows.iter().filter(|((k, _), _)| k == kind);
                let (n, times, bytes) = all.fold((0, 0, 0), |(n, t, b), (_, r)| (n + 1, t + r.times, b + r.bytes));
                let _ = write!(
                    out,
                    "; all {kind}, {n} kinds: {:.2} ({:.2} MB)",
                    times as f64 / frames,
                    bytes as f64 / 1e6 / frames
                );
            }
            shown += 1;
            if shown > EACH {
                continue;
            }
            let _ = write!(
                out,
                "; {kind}: {what}: {:.2} ({:.2} MB)",
                r.times as f64 / frames,
                r.bytes as f64 / 1e6 / frames
            );
            if r.same != 0 {
                let _ = write!(
                    out,
                    ", same bytes as before {:.2}, of them not written between {:.2}",
                    r.same as f64 / frames,
                    r.untouched as f64 / frames
                );
            }
        }
        out
    }
}

/// The things named of each kind of work, the largest first.
const EACH: usize = 24;

static WORK: Mutex<Option<Work>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Work) -> R) -> R {
    f(WORK.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Work::default))
}

pub(crate) fn on() -> bool {
    crate::cardzones::times()
}

/// The layer recorded work of `kind` for `what`, `bytes` of it.
pub(crate) fn did(kind: &'static str, bytes: u64, what: impl FnOnce() -> String) {
    if on() {
        let what = what();
        with(|w| w.did(kind, what, bytes, None));
    }
}

/// An upload whose bytes hash to `hash` into the host texture at `key`.
pub(crate) fn uploaded(kind: &'static str, bytes: u64, key: usize, hash: blake3::Hash, what: String) {
    if on() {
        with(|w| w.did(kind, what, bytes, Some((key, hash))));
    }
}

/// A list was recorded that writes the host texture at `key`.
pub(crate) fn wrote(key: usize) {
    if on() {
        with(|w| {
            if let Some(last) = w.last.get_mut(&key) {
                last.wrote = true;
            }
        });
    }
}

pub(crate) fn report(frames: f64) {
    let lines = with(|w| w.lines(frames));
    if !lines.is_empty() {
        tracing::info!("the layer's own card work by what it is for (LARP_CARD_TIMES), per frame{lines}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_are_told_from_changes_and_from_ones_written_between() {
        let (a, b) = (blake3::hash(b"a"), blake3::hash(b"b"));
        let mut w = Work::default();
        let send = |w: &mut Work, hash| w.did("up", "x".into(), 1_000_000, Some((1, hash)));
        send(&mut w, a);
        send(&mut w, a);
        w.last.get_mut(&1).unwrap().wrote = true;
        send(&mut w, a);
        send(&mut w, b);
        assert_eq!(
            w.lines(2.0),
            "; all up, 1 kinds: 2.00 (2.00 MB); up: x: 2.00 (2.00 MB), same bytes as before 1.00, of them not written between 0.50"
        );
        assert_eq!(w.lines(1.0), "");
        // What was sent last outlives a report.
        send(&mut w, b);
        assert!(w.lines(1.0).contains("not written between 1.00"));
    }

    #[test]
    fn a_kind_with_many_things_leaves_room_for_the_others() {
        let mut w = Work::default();
        for i in 0..200 {
            w.did("a", format!("thing {i}"), 1_000_000, None);
        }
        w.did("b", "one".into(), 0, None);
        let line = w.lines(1.0);
        assert!(line.contains("; all a, 200 kinds: 200.00 (200.00 MB)"), "{line}");
        assert_eq!(line.matches("; a: ").count(), EACH);
        assert!(line.contains("; b: one: 1.00"), "{line}");
    }
}
