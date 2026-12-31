//! The game's sound off while it is in the background, by the mute of its own
//! entry in Windows' volume mixer.
//!
//! Windows keeps that mute after the program ends, so a run that is killed
//! while muted would leave the game silent for good. What is muted is written
//! to a file first, and taken out of it when the sound is back: a run that
//! finds the file turns the sound back on.
//!
//! What the player muted in the mixer stays muted, and what they turn back on
//! while the game is in the background stays on.

use std::collections::BTreeSet;
use std::path::PathBuf;

/// How often an entry that is not there yet is looked for (a start makes it
/// late, an output that was unplugged may not come back). The file keeps it
/// for the next run.
const LOOKS: u32 = 600;

/// The game's own entries in the volume mixer: one for each output it plays on.
pub(super) trait Mixer {
    /// The name of each, the same in every run, and whether it is muted.
    /// `None`: could not be read now.
    fn entries(&self) -> Option<Vec<(String, bool)>>;
    fn set(&self, name: &str, muted: bool) -> bool;
}

pub(super) struct Sound {
    note: PathBuf,
    /// Muted here and not yet given back.
    muted: BTreeSet<String>,
    looks: u32,
    warned: bool,
}

impl Sound {
    pub(super) fn new(note: PathBuf) -> Self {
        let muted: BTreeSet<String> = std::fs::read_to_string(&note)
            .map(|text| text.lines().filter(|l| !l.is_empty()).map(str::to_owned).collect())
            .unwrap_or_default();
        if !muted.is_empty() {
            tracing::info!("background: the last run ended while muted, its sound is turned back on");
        }
        Self { note, muted, looks: 0, warned: false }
    }

    /// Brings the mixer to `mute`. Called again and again, for the entries
    /// that come later.
    pub(super) fn step(&mut self, mixer: &impl Mixer, mute: bool) {
        if mute {
            self.looks = 0;
            self.mute(mixer);
        } else if self.owes() {
            self.looks += 1;
            self.give_back(mixer);
        }
    }

    /// Whether sound is still to be given back, and looked for.
    pub(super) fn owes(&self) -> bool {
        !self.muted.is_empty() && self.looks < LOOKS
    }

    fn mute(&mut self, mixer: &impl Mixer) {
        for (name, muted) in mixer.entries().unwrap_or_default() {
            // One already here was muted once: if it plays now, the player wants it to.
            if muted || self.muted.contains(&name) {
                continue;
            }
            self.muted.insert(name.clone());
            let kept = self.write();
            if !kept || !mixer.set(&name, true) {
                self.muted.remove(&name);
                self.write();
                if !std::mem::replace(&mut self.warned, true) {
                    tracing::warn!(kept, "background: the game's sound could not be muted");
                }
            }
        }
    }

    fn give_back(&mut self, mixer: &impl Mixer) {
        let mut changed = false;
        for (name, muted) in mixer.entries().unwrap_or_default() {
            if self.muted.contains(&name) && (!muted || mixer.set(&name, false)) {
                self.muted.remove(&name);
                changed = true;
            }
        }
        if changed {
            self.write();
        }
    }

    /// Whether the file says what is muted.
    fn write(&self) -> bool {
        if self.muted.is_empty() {
            return match std::fs::remove_file(&self.note) {
                Err(e) => e.kind() == std::io::ErrorKind::NotFound,
                Ok(()) => true,
            };
        }
        let text: String = self.muted.iter().map(|name| format!("{name}\n")).collect();
        std::fs::write(&self.note, text).is_ok()
    }
}

pub(super) use mixer::Windows;

mod mixer {
    use windows::Win32::Media::Audio::{
        DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume,
        MMDeviceEnumerator, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    };
    use windows::core::Interface;

    /// The mixer of this PC. Used on one thread, which it makes a COM thread
    /// the first time.
    #[derive(Default)]
    pub(in crate::background) struct Windows {
        com: std::cell::OnceCell<()>,
    }

    impl Windows {
        fn each(&self, mut found: impl FnMut(String, &ISimpleAudioVolume)) -> windows::core::Result<()> {
            // SAFETY: COM calls on interfaces made here, on this thread; the
            // name is a string of the callee's, read once and freed.
            unsafe {
                self.com.get_or_init(|| {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                });
                let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                let outputs = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
                for i in 0..outputs.GetCount()? {
                    // One output that does not answer hides none of the others.
                    let Ok(output) = outputs.Item(i) else { continue };
                    let Ok(manager) = output.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
                    let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
                    for s in 0..sessions.GetCount().unwrap_or(0) {
                        let Ok(session) = sessions.GetSession(s).and_then(|s| s.cast::<IAudioSessionControl2>()) else {
                            continue;
                        };
                        if session.GetProcessId().ok() != Some(std::process::id()) {
                            continue;
                        }
                        let (Ok(name), Ok(volume)) = (session.GetSessionIdentifier(), session.cast::<ISimpleAudioVolume>())
                        else {
                            continue;
                        };
                        let text = name.to_string();
                        CoTaskMemFree(Some(name.0 as *const _));
                        if let Ok(text) = text
                            && !text.contains(['\r', '\n'])
                        {
                            found(text, &volume);
                        }
                    }
                }
            }
            Ok(())
        }
    }

    impl super::Mixer for Windows {
        fn entries(&self) -> Option<Vec<(String, bool)>> {
            let mut entries = Vec::new();
            self.each(|name, volume| {
                // SAFETY: a query of a live interface.
                if let Ok(muted) = unsafe { volume.GetMute() } {
                    entries.push((name, muted.as_bool()));
                }
            })
            .ok()?;
            Some(entries)
        }

        fn set(&self, name: &str, muted: bool) -> bool {
            let mut done = false;
            let asked = self.each(|found, volume| {
                if found == name {
                    // SAFETY: a call on a live interface, with no event context.
                    done |= unsafe { volume.SetMute(muted, std::ptr::null()) }.is_ok();
                }
            });
            asked.is_ok() && done
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Pc(RefCell<Vec<(String, bool)>>);

    impl Pc {
        fn with(entries: &[(&str, bool)]) -> Self {
            Self(RefCell::new(entries.iter().map(|&(n, m)| (n.to_owned(), m)).collect()))
        }

        fn muted(&self) -> Vec<bool> {
            self.0.borrow().iter().map(|e| e.1).collect()
        }
    }

    impl Mixer for Pc {
        fn entries(&self) -> Option<Vec<(String, bool)>> {
            Some(self.0.borrow().clone())
        }

        fn set(&self, name: &str, muted: bool) -> bool {
            let mut entries = self.0.borrow_mut();
            let Some(entry) = entries.iter_mut().find(|e| e.0 == name) else { return false };
            entry.1 = muted;
            true
        }
    }

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("larp-hle-sound-{name}-{}", std::process::id()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn note(&self) -> PathBuf {
            self.0.join("background-mute.txt")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_sound_goes_and_comes_back_and_the_players_own_mute_stays() {
        let folder = Folder::new("back");
        let pc = Pc::with(&[("speakers", false), ("headset", true)]);
        let mut sound = Sound::new(folder.note());
        sound.step(&pc, false);
        assert_eq!(pc.muted(), [false, true]);
        sound.step(&pc, true);
        assert_eq!(pc.muted(), [true, true]);
        assert_eq!(std::fs::read_to_string(folder.note()).unwrap(), "speakers\n");
        sound.step(&pc, false);
        assert_eq!(pc.muted(), [false, true]);
        assert!(!folder.note().exists());
    }

    #[test]
    fn a_run_killed_while_muted_has_its_sound_back_in_the_next_even_if_it_starts_late() {
        let folder = Folder::new("killed");
        let pc = Pc::with(&[("speakers", false)]);
        Sound::new(folder.note()).step(&pc, true);
        assert_eq!(pc.muted(), [true]);

        let mut next = Sound::new(folder.note());
        next.step(&Pc::default(), false);
        assert!(folder.note().exists(), "nothing there yet: still to be given back");
        next.step(&pc, false);
        assert_eq!(pc.muted(), [false]);
        assert!(!folder.note().exists());
    }

    #[test]
    fn an_output_that_comes_later_is_muted_too_and_one_the_player_turned_on_is_left() {
        let folder = Folder::new("later");
        let pc = Pc::with(&[("speakers", false)]);
        let mut sound = Sound::new(folder.note());
        sound.step(&pc, true);
        pc.0.borrow_mut()[0].1 = false;
        pc.0.borrow_mut().push(("headset".into(), false));
        sound.step(&pc, true);
        assert_eq!(pc.muted(), [false, true]);
        sound.step(&pc, false);
        assert_eq!(pc.muted(), [false, false]);
        assert!(!folder.note().exists());
    }

    #[test]
    fn nothing_is_muted_that_the_next_run_could_not_give_back() {
        let folder = Folder::new("unwritten");
        let pc = Pc::with(&[("speakers", false)]);
        let mut sound = Sound::new(folder.0.join("no such folder").join("note.txt"));
        sound.step(&pc, true);
        assert_eq!(pc.muted(), [false]);
    }

    /// On this PC's own mixer: a silent stream of the test's, muted and back.
    #[test]
    #[ignore = "needs a playback device"]
    fn windows_mutes_this_process_and_gives_it_back() {
        use windows::Win32::Media::Audio::*;
        use windows::Win32::System::Com::*;
        let folder = Folder::new("windows");
        let pc = Windows::default();
        assert!(pc.entries().is_some());
        // SAFETY: COM calls on interfaces made here; the format is the
        // callee's own and freed after its last use.
        let _playing = unsafe {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let output = devices.GetDefaultAudioEndpoint(eRender, eConsole).unwrap();
            let client: IAudioClient = output.Activate(CLSCTX_ALL, None).unwrap();
            let format = client.GetMixFormat().unwrap();
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 1_000_000, 0, format, None).unwrap();
            CoTaskMemFree(Some(format as *const _));
            client.Start().unwrap();
            client
        };
        let before = pc.entries().unwrap();
        assert!(!before.is_empty() && before.iter().all(|e| !e.1), "{before:?}");
        let mut sound = Sound::new(folder.note());
        sound.step(&pc, true);
        assert!(pc.entries().unwrap().iter().all(|e| e.1));
        assert!(folder.note().exists());
        // As the next run would.
        let mut next = Sound::new(folder.note());
        next.step(&pc, false);
        assert_eq!(pc.entries().unwrap(), before);
        assert!(!folder.note().exists());
    }
}
