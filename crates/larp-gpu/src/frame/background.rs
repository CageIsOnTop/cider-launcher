//! `background_fps`: the most frames a second the title makes while another
//! program's window is in front. Off by default.
//!
//! The title's blocking flip is held before the clock looks at it, so to the
//! clock, the cap and the title it is one more slow frame. Nothing of the
//! foreground's pacing changes, and the hold ends at once when the game comes
//! back to the front.
//!
//! The idea is that of Suspect's `SUSPECT_UNFOCUSED_FPS` (3.2.2,
//! GPL-3.0-or-later), which changes the clock's interval instead.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The cap, 0 for none.
static FPS: AtomicU32 = AtomicU32::new(0);
static AWAY: AtomicBool = AtomicBool::new(false);
/// [`FPS`] is set and [`AWAY`]: all the foreground ever reads.
static HOLDS: AtomicBool = AtomicBool::new(false);

struct Held {
    /// When the last held flip was let go.
    last: Option<Instant>,
}

static HELD: Mutex<Held> = Mutex::new(Held { last: None });
static BACK: Condvar = Condvar::new();

fn update(change: impl FnOnce()) {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    change();
    let holds = AWAY.load(Ordering::Relaxed) && FPS.load(Ordering::Relaxed) != 0;
    if HOLDS.swap(holds, Ordering::Relaxed) != holds {
        held.last = None;
        tracing::info!(on = holds, fps = FPS.load(Ordering::Relaxed), "frame pacing: background frame rate cap");
    }
    drop(held);
    BACK.notify_all();
}

/// `None` or 0: no cap.
pub fn set_fps(fps: Option<u32>) {
    update(|| FPS.store(fps.unwrap_or(0), Ordering::Relaxed));
}

/// Whether another program's window is in front of the game's.
pub fn set_away(away: bool) {
    if AWAY.load(Ordering::Relaxed) != away {
        update(|| AWAY.store(away, Ordering::Relaxed));
    }
}

/// Whether flips are held now.
#[inline]
pub(crate) fn holds() -> bool {
    HOLDS.load(Ordering::Relaxed)
}

/// Holds this flip until a frame of the cap has passed since the last one, for
/// at most `most`. How long that was.
pub(super) fn hold(most: Duration) -> Duration {
    let entered = Instant::now();
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        let fps = FPS.load(Ordering::Relaxed);
        if !holds() || fps == 0 {
            break;
        }
        let now = Instant::now();
        let until = held.last.map_or(now, |last| last + super::interval_of(fps)).min(entered + most);
        if now >= until {
            held.last = Some(now);
            break;
        }
        held = BACK.wait_timeout(held, until - now).unwrap_or_else(PoisonError::into_inner).0;
    }
    entered.elapsed()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(5);

    /// One test: the cap is the process'.
    #[test]
    fn flips_are_held_only_away_from_the_game_and_let_go_when_it_is_back() {
        set_fps(None);
        set_away(true);
        assert!(!holds(), "no cap was chosen");
        set_away(false);
        set_fps(Some(20));
        assert!(!holds(), "the game is in front");

        set_away(true);
        assert!(holds());
        assert!(hold(LONG) < Duration::from_millis(25), "the first frame away has nothing to wait for");
        let start = Instant::now();
        for _ in 0..3 {
            hold(LONG);
        }
        assert!(start.elapsed() >= Duration::from_millis(149), "three frames at 20 a second: {:?}", start.elapsed());
        let short = hold(Duration::from_millis(5));
        assert!(short < Duration::from_millis(40), "the title's own time-out is kept: {short:?}");

        // Two seconds a frame: only coming back can end the wait this soon.
        set_fps(Some(1));
        hold(LONG);
        let waits = std::thread::spawn(|| hold(LONG));
        std::thread::sleep(Duration::from_millis(100));
        set_away(false);
        let waited = waits.join().unwrap();
        assert!(waited < Duration::from_millis(900), "held on after the game came back: {waited:?}");
        assert!(!holds());
        assert!(hold(LONG) < Duration::from_millis(25));
        set_fps(None);
    }
}
