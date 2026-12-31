//! What changes while another program's window is in front of the game's: the
//! frame rate cap (`background_fps`), the sound (`background_mute`), and
//! Windows' keyboard shortcuts, which are the game's only while it is in front
//! (`sticky_keys_guard`, [`larp_core::shortcuts`]).
//!
//! One thread asks Windows whose window is in front: at once when the title's
//! window is told of a change ([`look`]), and every so often for the windows
//! that are told nothing here. Until the game has been in front once, nothing
//! counts as away: a start that takes long is not slowed or muted.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, Once, PoisonError};
use std::time::Duration;

mod sound;

const EVERY_IN_FRONT: Duration = Duration::from_secs(2);
const EVERY_AWAY: Duration = Duration::from_millis(500);

static MUTE: AtomicBool = AtomicBool::new(false);
static ASKED: Mutex<bool> = Mutex::new(false);
static ASK: Condvar = Condvar::new();

/// `background_mute`.
pub fn mute(on: bool) {
    if MUTE.swap(on, Ordering::Relaxed) != on {
        look();
    }
}

/// Something may have changed: looks again now.
pub fn look() {
    *ASKED.lock().unwrap_or_else(PoisonError::into_inner) = true;
    ASK.notify_one();
}

/// Starts the thread, once the title has a window.
pub fn start() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let note = crate::runtime::title().settings_file().with_file_name("background-mute.txt");
        let started = std::thread::Builder::new().name("cider: background".into()).spawn(move || watch(note));
        if let Err(e) = started {
            tracing::warn!("background: not watched ({e}): no cap, mute or shortcut guard this run");
        }
    });
}

/// Whether the game is in front, from what Windows last said.
#[derive(Default)]
struct Place {
    /// `None` until the game was in front once.
    front: Option<bool>,
}

impl Place {
    /// `ours`: whether the window in front is the game's, `None` with none
    /// there (between two windows).
    fn seen(&mut self, ours: Option<bool>) {
        match ours {
            Some(true) => self.front = Some(true),
            Some(false) if self.front.is_some() => self.front = Some(false),
            _ => {}
        }
    }

    fn in_front(&self) -> bool {
        self.front == Some(true)
    }

    fn away(&self) -> bool {
        self.front == Some(false)
    }
}

fn watch(note: std::path::PathBuf) {
    let mut place = Place::default();
    let mut sound = sound::Sound::new(note);
    let windows = sound::Windows::default();
    loop {
        place.seen(ours_in_front());
        larp_gpu::frame::background::set_away(place.away());
        larp_core::shortcuts::window_in_front(place.in_front());
        sound.step(&windows, place.away() && MUTE.load(Ordering::Relaxed));

        let every = if place.away() || sound.owes() { EVERY_AWAY } else { EVERY_IN_FRONT };
        let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
        if !*asked {
            asked = ASK.wait_timeout(asked, every).unwrap_or_else(PoisonError::into_inner).0;
        }
        let told = std::mem::take(&mut *asked);
        drop(asked);
        if told {
            // The message comes while Windows is still changing windows.
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

fn ours_in_front() -> Option<bool> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut process = 0;
    // SAFETY: queries; a window gone meanwhile leaves `process` at 0.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return None;
        }
        GetWindowThreadProcessId(window, &mut process);
    }
    (process != 0).then(|| process == std::process::id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_away_until_the_game_was_in_front() {
        let mut place = Place::default();
        place.seen(Some(false));
        place.seen(None);
        assert!(!place.away() && !place.in_front(), "a start behind another window");
        place.seen(Some(true));
        assert!(place.in_front() && !place.away());
        place.seen(None);
        assert!(place.in_front(), "between two windows");
        place.seen(Some(false));
        assert!(place.away() && !place.in_front());
        place.seen(None);
        assert!(place.away());
        place.seen(Some(true));
        assert!(place.in_front());
    }
}
