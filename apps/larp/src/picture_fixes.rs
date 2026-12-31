//! Corrections of the title's own picture faults, each opt-in with a switch of
//! its own (the launcher's Experimental tab): none has been proven in the game
//! by this project, and with every switch unset nothing is read or written.
//!
//! They come from VIctory Suspect 3.2.2 (GPL-3.0-or-later); each file names who
//! found and wrote it. Two more, for far plants and for the light behind what
//! moves, are shaders: `larp_shader` `emit::far_plants` and `larp_gpu`
//! `shader_replace` (`LARP_FAR_PLANTS`, `LARP_STEADY_LIGHT`).

mod first_speed;
mod phone_exposure;
mod water_glass;
mod water_order;

fn is_on(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|v| ["1", "on", "true", "yes"].iter().any(|on| v.eq_ignore_ascii_case(on)))
}

/// Whether the switch `name` asks for its fix: only an on word does.
fn asked(name: &str) -> bool {
    is_on(std::env::var(name).ok().as_deref())
}

/// Puts in the fixes that are asked for.
///
/// # Safety
/// `base` is the mapped title image of `size` bytes whose original hash is
/// `blake3_hex`, and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize) {
    water_glass::install(blake3_hex, base);
    phone_exposure::install(blake3_hex, base);
    // SAFETY: the caller's promise.
    unsafe {
        first_speed::install(blake3_hex, base);
        water_order::install(blake3_hex, base, size);
    }
}

/// Pages of the tests' own, to run small pieces of code in.
#[cfg(test)]
mod memory {
    pub const MEM_COMMIT: u32 = 0x1000;
    pub const MEM_RESERVE: u32 = 0x2000;
    pub const MEM_RELEASE: u32 = 0x8000;
    pub const PAGE_EXECUTE_READWRITE: u32 = 0x40;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn VirtualAlloc(at: *const u8, len: usize, kind: u32, protect: u32) -> *mut u8;
        pub fn VirtualFree(at: *mut u8, len: usize, kind: u32) -> i32;
    }
}

#[cfg(test)]
mod tests {
    use super::is_on;

    #[test]
    fn only_an_on_word_asks_for_a_fix() {
        for on in ["1", " 1 ", "on", "TRUE", "yes"] {
            assert!(is_on(Some(on)), "{on:?}");
        }
        for off in [None, Some(""), Some("0"), Some("off"), Some("no"), Some("2"), Some("probe")] {
            assert!(!is_on(off), "{off:?}");
        }
    }
}
