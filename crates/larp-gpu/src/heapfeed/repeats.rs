//! `LARP_HEAP_REPEATS=1`: how much of what goes up to the fed graphics heap
//! the card holds already. Every byte announced is compared with the last one
//! announced at its place, kept in the PC's memory. Counts only: nothing is
//! left out. For diagnosis, as it copies the heap's whole stream once more.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use super::{EVENTS, Event};

/// The card's lines are compared in these: what a copy could be cut at.
const BLOCK: usize = 256;
const CHUNK: usize = BLOCK * 256;

struct Model {
    bytes: Vec<u8>,
    /// Blocks announced whole or in part since the count began.
    seen: Vec<bool>,
}

static MODEL: Mutex<Model> = Mutex::new(Model { bytes: Vec::new(), seen: Vec::new() });

/// By event: announcements, their bytes, bytes in blocks that are the same,
/// announcements the same from end to end and their bytes.
static COUNTS: [[AtomicU64; 5]; EVENTS] = [const { [const { AtomicU64::new(0) }; 5] }; EVENTS];

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_HEAP_REPEATS").is_some_and(|v| v == "1"))
}

impl Model {
    /// `new` goes to `at`: how many of its bytes lie in blocks that hold the
    /// same already. A block not seen before is new, whatever it holds.
    fn takes(&mut self, at: usize, new: &[u8]) -> usize {
        let end = at + new.len();
        if self.bytes.len() < end {
            let len = end.next_multiple_of(BLOCK);
            self.bytes.resize(len, 0);
            self.seen.resize(len / BLOCK, false);
        }
        let (mut same, mut from) = (0, at);
        while from < end {
            let to = ((from / BLOCK + 1) * BLOCK).min(end);
            let bytes = &new[from - at..to - at];
            let old = &mut self.bytes[from..to];
            if self.seen[from / BLOCK] && old == bytes {
                same += bytes.len();
            } else {
                old.copy_from_slice(bytes);
            }
            self.seen[from / BLOCK] = true;
            from = to;
        }
        same
    }
}

/// The title's bytes `[from, to)`, `start` the heap's first, are announced.
pub(super) fn announced(start: usize, from: usize, to: usize, event: Event) {
    thread_local! {
        static READ: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let same = READ.with_borrow_mut(|read| {
        read.resize(CHUNK, 0);
        let (mut same, mut at) = (0, from);
        while at < to {
            let len = CHUNK.min(to - at);
            super::take(at, read.as_mut_ptr(), len);
            same += MODEL.lock().unwrap_or_else(|e| e.into_inner()).takes(at - start, &read[..len]);
            at += len;
        }
        same
    });
    let len = to - from;
    let whole = same == len;
    for (count, n) in COUNTS[event as usize].iter().zip([1, len, same, usize::from(whole), if whole { len } else { 0 }]) {
        count.fetch_add(n as u64, Relaxed);
    }
}

pub(super) fn line(frames: f64) {
    if !on() {
        return;
    }
    const NAMES: [&str; EVENTS] = [
        "cache write-backs",
        "the frame heaps' flip",
        "transient releases",
        "transient kicks",
        "retired transient pages",
        "material constants",
        "the record pool",
        "views' instance lists",
        "writes of ours",
    ];
    let mut out = String::new();
    for (name, counts) in NAMES.iter().zip(&COUNTS) {
        let [n, bytes, same, whole, whole_bytes] = counts.each_ref().map(|c| c.swap(0, Relaxed) as f64 / frames);
        if n > 0.0 {
            out += &format!(
                "; {name}: {n:.1} of {:.2} MB, same {:.2} MB, wholly the same {whole:.1} of {:.2} MB",
                bytes / 1e6,
                same / 1e6,
                whole_bytes / 1e6
            );
        }
    }
    tracing::info!("the fed graphics heap's repeats (LARP_HEAP_REPEATS), per frame{out}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_the_same_as_before_are_told_from_new_and_changed_ones() {
        let mut m = Model { bytes: Vec::new(), seen: Vec::new() };
        let zeros = vec![0; 3 * BLOCK];
        // Never announced before, so the card is not known to hold them.
        assert_eq!(m.takes(BLOCK, &zeros), 0);
        assert_eq!(m.takes(BLOCK, &zeros), 3 * BLOCK);
        let mut changed = zeros.clone();
        changed[BLOCK + 7] = 1;
        assert_eq!(m.takes(BLOCK, &changed), 2 * BLOCK);
        assert_eq!(m.takes(BLOCK, &changed), 3 * BLOCK);
        // Parts of blocks count by their own bytes.
        assert_eq!(m.takes(2 * BLOCK + 4, &changed[BLOCK + 4..BLOCK + 40]), 36);
        assert_eq!(m.takes(2 * BLOCK + 4, &[0; 36]), 0);
    }
}
