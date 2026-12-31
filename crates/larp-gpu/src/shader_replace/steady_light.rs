//! Our own resolve of the screen probes' light over the frames, in place of the title's program [`PROGRAM`]
//! (`CS_ScreenProbes_TemporalResolve_ReflectiveCaustics`) and of the folder's file for it. It computes what they do, and:
//!
//! - a pixel that has just come into view starts from the settled light of the same surface close by, where what stood
//!   in front of it stands still in the world, and not from its one raw sample. Without it a dark trail with bright
//!   specks follows a character in front of a pale wall while the camera turns;
//! - a pixel whose history is five frames old at most takes this frame's light as a mean over the same surface.
//!
//! Opt-in with [`SWITCH`]`=1`: unproven in the game here, and its extra reads cost some of the card's time. The program
//! (`shaders/steady-light/`, its head names those it comes from) is compiled into the executable, for the view heap of
//! a million descriptors alone; without the switch, on another heap, or where the translation is not what the program
//! takes it to be ([`why_not`]), what ran before runs.
//!
//! From VIctory Suspect 3.2.2 (`probe_resolve.rs`, GPL-3.0-or-later), after 808squigg's Fidelity (9785735) and build 19
//! of Kelvaroq-Resurrectum (both GPL-3.0-or-later).

use std::path::Path;
use std::sync::OnceLock;

use larp_shader::emit::{HostShader, StaticSampler, USER_GROUP_BASE, UserData};
use larp_shader::{RootType, ShaderKind};

use super::{File, checked};

/// Whether it is taken, read once at the start: only `1` does.
const SWITCH: &str = "LARP_STEADY_LIGHT";
/// The title's program, by the first 16 hex digits of its container's BLAKE3.
const PROGRAM: &str = "34fb51b8a0312e82";
const STAGE: &str = "compute";
/// Where the program reads the title's two descriptor tables: `ud[1].x` and `ud[1].y`, by root parameter.
const TABLES: [(u8, u32); 2] = [(0, 4), (1, 5)];

static OFFERED: OnceLock<Option<File>> = OnceLock::new();

/// The compiled program, taken if the switch asks for it.
pub fn offer(code: &[u8]) {
    let asked = std::env::var(SWITCH).ok().is_some_and(|v| v.trim() == "1");
    OFFERED.get_or_init(|| {
        if !asked {
            return None;
        }
        match checked(Path::new("built-in/34fb51b8a0312e82.compute.dxil"), code.to_vec(), STAGE, ShaderKind::Compute, true) {
            Ok(file) => {
                tracing::info!("steady light: our own resolve of the screen probes' light is asked for ({SWITCH})");
                Some(file)
            }
            Err(why) => {
                tracing::warn!("steady light: left out, {why}");
                None
            }
        }
    });
}

/// What the identity of the replacements takes: the program's code, if it is asked for.
pub(super) fn code() -> Option<&'static [u8]> {
    OFFERED.get()?.as_ref().map(|f| f.bytes.as_slice())
}

/// The program for `hash` of `stage` in place of the code of `host`, and the interface it takes ([`with_tables`]); `None`, with one line in the log where it was asked
/// for, when what ran before has to run.
pub(super) fn select(hash: &str, stage: &str, host: &HostShader) -> Option<(&'static File, HostShader)> {
    if (hash, stage) != (PROGRAM, STAGE) {
        return None;
    }
    let file = OFFERED.get()?.as_ref()?;
    let slots = (larp_shader::emit::view_heap_limit(), larp_shader::emit::heap_view_slot());
    let with = with_tables(host);
    match why_not(&with, slots, larp_shader::emit::host_max_wave()) {
        None => Some((file, with)),
        Some(why) => {
            tracing::warn!(hash, "steady light: left out: {why}");
            None
        }
    }
}

/// `host` with the addresses of both tables. The translation names no table all of whose entries it binds directly, and
/// this program reads every entry through its table's list; the lists themselves are made for every table the title's
/// program uses (`pipeline::host::Plan`). A place that holds another word is left as it is, for [`why_not`].
fn with_tables(host: &HostShader) -> HostShader {
    let mut with = host.clone();
    for (slot, index) in TABLES {
        let known = with.user_data.iter().any(|u| u.index == index || (u.root, u.slot) == (RootType::Table, slot));
        if !known {
            with.user_data.push(UserData { index, slot, root: RootType::Table, dword: 0 });
        }
    }
    with
}

/// What of the host or of the translation `host` is not as the program takes it to be. What it binds at all is checked
/// for it as for every replacement ([`super::apply`]).
fn why_not(host: &HostShader, slots: (u32, u32), most_lanes: u32) -> Option<String> {
    if most_lanes < 32 {
        return Some(format!("it runs in waves of 32 lanes, and the host's have at most {most_lanes}"));
    }
    if slots != (999_999, 606_783) {
        return Some(format!("it is not made for a view heap with these slots of ours: {slots:?}"));
    }
    for (slot, place) in TABLES {
        let at = host.user_data.iter().find(|u| (u.root, u.slot, u.dword) == (RootType::Table, slot, 0)).map(|u| u.index);
        if at != Some(place) {
            return Some(format!("the descriptor table of root parameter {slot} is at user-data dword {at:?}, not {place}"));
        }
    }
    if host.user_data.iter().any(|u| u.root == RootType::Other(USER_GROUP_BASE)) {
        return Some("the title's dispatch can run in parts, and the program does not count them".to_owned());
    }
    if !matches!(&host.static_samplers[..], [nearest, linear] if samples(nearest, false) && samples(linear, true)) {
        return Some("its two samplers are not the title's nearest and linear ones".to_owned());
    }
    None
}

/// Whether the sampler reads a picture up to its edge, the nearest texel or the four around.
fn samples(s: &StaticSampler, linear: bool) -> bool {
    // D3D12_FILTER: bits 2 and 4 the four around, magnified and minified; 6 anisotropic; from 7 on a comparison or the
    // least or the most of the four. Its bit 0, between mips, is left out: every picture is read at its first.
    const AROUND: u32 = 0x14;
    const CLAMP: u32 = 3;
    s.filter & !1 == if linear { AROUND } else { 0 } && s.address[..2] == [CLAMP; 2] && s.mip_lod_bias == 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The title's program as it is translated with the entries of its first table bound directly.
    fn host(user_data: Vec<UserData>) -> HostShader {
        let mut host = larp_shader::emit::host::stub_ps();
        host.user_data = user_data;
        let sampler = |filter| StaticSampler {
            filter,
            address: [3; 3],
            mip_lod_bias: 0.0,
            max_anisotropy: 1,
            comparison: 0,
            border: 0,
            min_lod: 0.0,
            max_lod: 0.0,
        };
        host.static_samplers = vec![sampler(0), sampler(0x14)];
        host
    }

    #[test]
    fn a_table_the_translation_leaves_out_gets_its_address_unless_its_place_is_taken() {
        const SLOTS: (u32, u32) = (999_999, 606_783);
        let word = |index, slot, root| UserData { index, slot, root, dword: 0 };
        let second = word(5, 1, RootType::Table);
        let zero = word(6, 0, RootType::Other(larp_shader::emit::USER_ZERO));
        let made = with_tables(&host(vec![second, zero]));
        assert_eq!(made.user_data, [second, zero, word(4, 0, RootType::Table)]);
        assert_eq!(why_not(&made, SLOTS, 32), None);
        // Both there: as it was.
        assert_eq!(with_tables(&made).user_data, made.user_data);
        // The place holds something else, or the table is elsewhere: refused, and nothing is put over it.
        for other in [word(4, 0, RootType::Constants), word(7, 0, RootType::Table)] {
            let kept = with_tables(&host(vec![second, other]));
            assert_eq!(kept.user_data, [second, other]);
            assert!(why_not(&kept, SLOTS, 32).is_some_and(|why| why.contains("descriptor table")));
        }
        assert!(why_not(&made, SLOTS, 16).is_some() && why_not(&made, (1, 0), 32).is_some());
    }

    #[test]
    fn only_plain_clamped_samplers_are_taken() {
        let sampler = |filter, address, mip_lod_bias| StaticSampler {
            filter,
            address: [address; 3],
            mip_lod_bias,
            max_anisotropy: 1,
            comparison: 0,
            border: 0,
            min_lod: 0.0,
            max_lod: 0.0,
        };
        assert!(samples(&sampler(0, 3, 0.0), false) && samples(&sampler(1, 3, 0.0), false));
        assert!(samples(&sampler(0x14, 3, 0.0), true) && samples(&sampler(0x15, 3, 0.0), true));
        assert!(!samples(&sampler(0x14, 3, 0.0), false) && !samples(&sampler(0, 3, 0.0), true));
        assert!(!samples(&sampler(0x14, 1, 0.0), true), "wrapped");
        assert!(!samples(&sampler(0x14, 3, -1.0), true), "biased");
        assert!(!samples(&sampler(0x55, 3, 0.0), true), "anisotropic");
        assert!(!samples(&sampler(0x94, 3, 0.0), true), "a comparison");
    }
}
