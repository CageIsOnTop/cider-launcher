//! The picture settings as one short code to send to another player.
//!
//! A code is `CIDER1-` and Crockford's base32 of: for each setting that is not
//! at its default, how far its number is from the one before (7 bits a byte,
//! the high bit for more) and the place of its word ([`ROWS`]), then two check
//! bytes. It holds nothing else, so nothing of the sender's PC can be in one,
//! and one made up can only choose what the settings page offers.
//!
//! A setting without an entry is at its default: a code is the whole picture,
//! not a change to the reader's.
//!
//! The idea is that of Suspect's settings codes (3.2.2, GPL-3.0-or-later),
//! whose format is another.

use std::collections::BTreeMap;

use anyhow::{Result, bail};
use serde::Serialize;

use crate::{
    config::LaunchOptions,
    settings::{DEFAULT, Values},
};

#[path = "settings_code_table.rs"]
mod table;
use table::ROWS;

const PREFIX: &str = "CIDER";
const FORMAT: &str = "1";
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// A chat message with a code in it, not a file.
const MOST_TEXT: usize = 8192;

/// What a code says: the settings that are not at their default.
#[derive(Debug, PartialEq)]
pub(crate) struct Code {
    values: BTreeMap<&'static str, &'static str>,
    /// How many settings only a newer Cider knows.
    newer: usize,
}

#[derive(Serialize)]
pub(crate) struct Change {
    key: &'static str,
    from: String,
    to: String,
}

#[derive(Serialize)]
pub(crate) struct Preview {
    changes: Vec<Change>,
    newer: usize,
}

/// A launch option as a word of its row; `None` for a setting of settings.ini.
fn launch_word<'a>(launch: &'a LaunchOptions, key: &str) -> Option<&'a str> {
    let switch = |on| if on { "on" } else { "off" };
    Some(match key {
        "console" => &launch.console,
        "dlssPreset" => &launch.dlss_preset,
        "rrPreset" => &launch.rr_preset,
        "dlssInt8" => &launch.dlss_int8,
        "weatherFix" => switch(launch.weather_fix),
        "rainFix" => switch(launch.rain_fix),
        "farPlants" => switch(launch.far_plants),
        "steadyLight" => switch(launch.steady_light),
        "firstSpeed" => switch(launch.first_speed),
        "waterOrder" => switch(launch.water_order),
        "phoneExposure" => switch(launch.phone_exposure),
        "waterGlass" => switch(launch.water_glass),
        _ => return None,
    })
}

fn set_launch(launch: &mut LaunchOptions, key: &str, word: &str) -> bool {
    match key {
        "console" => launch.console = word.into(),
        "dlssPreset" => launch.dlss_preset = word.into(),
        "rrPreset" => launch.rr_preset = word.into(),
        "dlssInt8" => launch.dlss_int8 = word.into(),
        "weatherFix" => launch.weather_fix = word == "on",
        "rainFix" => launch.rain_fix = word == "on",
        "farPlants" => launch.far_plants = word == "on",
        "steadyLight" => launch.steady_light = word == "on",
        "firstSpeed" => launch.first_speed = word == "on",
        "waterOrder" => launch.water_order = word == "on",
        "phoneExposure" => launch.phone_exposure = word == "on",
        "waterGlass" => launch.water_glass = word == "on",
        _ => return false,
    }
    true
}

fn default_word(key: &str) -> String {
    launch_word(&LaunchOptions::default(), key).unwrap_or(DEFAULT).into()
}

fn current_word(launch: &LaunchOptions, values: &Values, key: &str) -> String {
    launch_word(launch, key)
        .or_else(|| values.get(key).map(String::as_str))
        .unwrap_or(DEFAULT)
        .into()
}

pub(crate) fn make(launch: &LaunchOptions, values: &Values) -> String {
    let mut bytes = Vec::new();
    let mut last = 0;
    for &(id, key, words) in ROWS {
        let word = current_word(launch, values, key);
        if word == default_word(key) {
            continue;
        }
        let Some(place) = words.iter().position(|w| *w == word) else { continue };
        let mut skip = id - last;
        while skip > 0x7f {
            bytes.push(skip as u8 | 0x80);
            skip >>= 7;
        }
        bytes.extend([skip as u8, place as u8]);
        last = id;
    }
    let check = check(&bytes);
    bytes.extend(check.to_be_bytes());
    format!("{PREFIX}{FORMAT}-{}", base32(&bytes))
}

/// The first whole code in a text.
pub(crate) fn read(text: &str) -> Result<Code> {
    // Bytes, for a cut in the middle of a character is no character boundary.
    let text = &text.as_bytes()[..text.len().min(MOST_TEXT)];
    let mut problem = "settings-code-none";
    for (at, start) in text.windows(PREFIX.len()).enumerate() {
        if !start.eq_ignore_ascii_case(PREFIX.as_bytes()) {
            continue;
        }
        let rest = &text[at + PREFIX.len()..];
        let word = |bytes: &[u8]| bytes.iter().take_while(|b| b.is_ascii_alphanumeric()).count();
        let format = word(rest);
        if format == 0 || !rest[..format].iter().all(u8::is_ascii_digit) || rest.get(format) != Some(&b'-') {
            continue;
        }
        let body = &rest[format + 1..];
        let body = &body[..word(body)];
        if &rest[..format] != FORMAT.as_bytes() {
            problem = "settings-code-newer";
        } else if let Some(code) = unbase32(body).and_then(|bytes| decode(&bytes)) {
            return Ok(code);
        } else {
            problem = "settings-code-broken";
        }
    }
    bail!(problem)
}

fn decode(bytes: &[u8]) -> Option<Code> {
    let (content, sum) = bytes.split_last_chunk::<2>()?;
    if check(content) != u16::from_be_bytes(*sum) {
        return None;
    }
    let mut code = Code { values: BTreeMap::new(), newer: 0 };
    let mut content = content.iter().copied();
    let mut id = 0u32;
    while let Some(mut byte) = content.next() {
        let (mut skip, mut shift) = (0u32, 0);
        loop {
            skip |= u32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift > 14 {
                return None;
            }
            byte = content.next()?;
        }
        if skip == 0 {
            return None;
        }
        id += skip;
        let place = usize::from(content.next()?);
        match ROWS.iter().find(|row| row.0 == id).and_then(|row| Some((row.1, *row.2.get(place)?))) {
            Some((key, word)) => {
                code.values.insert(key, word);
            }
            None => code.newer += 1,
        }
    }
    Some(code)
}

impl Code {
    /// The reader's settings with the picture of this code in them.
    pub(crate) fn onto(&self, launch: &LaunchOptions, values: &Values) -> (LaunchOptions, Values) {
        let (mut launch, mut values) = (launch.clone(), values.clone());
        for &(_, key, _) in ROWS {
            let word = self.word(key);
            if !set_launch(&mut launch, key, &word) {
                if word == DEFAULT {
                    values.remove(key);
                } else {
                    values.insert(key.into(), word);
                }
            }
        }
        (launch, values)
    }

    pub(crate) fn preview(&self, launch: &LaunchOptions, values: &Values) -> Preview {
        let changes = ROWS
            .iter()
            .map(|&(_, key, _)| Change { key, from: current_word(launch, values, key), to: self.word(key) })
            .filter(|change| change.from != change.to)
            .collect();
        Preview { changes, newer: self.newer }
    }

    fn word(&self, key: &str) -> String {
        self.values.get(key).map_or_else(|| default_word(key), |word| (*word).into())
    }
}

/// CRC-16/CCITT-FALSE: any slip of one or two characters next to each other
/// changes it.
fn check(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xffff, |sum, byte| {
        (0..8).fold(sum ^ (u16::from(*byte) << 8), |sum, _| (sum << 1) ^ if sum & 0x8000 == 0 { 0 } else { 0x1021 })
    })
}

fn base32(bytes: &[u8]) -> String {
    let mut text = String::new();
    let (mut held, mut bits) = (0u32, 0);
    for byte in bytes {
        held = held << 8 | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            text.push(ALPHABET[(held >> bits & 31) as usize] as char);
        }
    }
    if bits > 0 {
        text.push(ALPHABET[(held << (5 - bits) & 31) as usize] as char);
    }
    text
}

fn unbase32(text: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let (mut held, mut bits) = (0u32, 0);
    for letter in text {
        let letter = match letter.to_ascii_uppercase() {
            b'O' => b'0',
            b'I' | b'L' => b'1',
            other => other,
        };
        held = held << 5 | ALPHABET.iter().position(|a| *a == letter)? as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push((held >> bits) as u8);
        }
    }
    // What is left fills up the last character, with zeros.
    (bits < 5 && held & ((1 << bits) - 1) == 0).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config, settings};
    use std::collections::BTreeSet;

    fn picture() -> (LaunchOptions, Values) {
        let launch = LaunchOptions { console: "series-x".into(), rain_fix: false, ..LaunchOptions::default() };
        let values = Values::from(
            [("upscaler", "dlss"), ("upscaler_mode", "quality"), ("motion_blur", "off"), ("manual_mip_bias", "-1")]
                .map(|(k, v)| (k.to_owned(), v.to_owned())),
        );
        (launch, values)
    }

    /// A new setting must be put in one of the two lists, and a new choice at
    /// the end of its row.
    #[test]
    fn every_setting_of_a_profile_is_in_the_table_or_left_out_on_purpose() {
        let shared: BTreeSet<_> = ROWS.iter().map(|row| row.1).collect();
        assert_eq!(shared.len(), ROWS.len());
        assert!(ROWS.windows(2).all(|pair| pair[0].0 < pair[1].0) && ROWS[0].0 == 1);
        assert!(ROWS.iter().all(|row| row.2.len() <= 256));
        for def in settings::SETTINGS.iter().filter(|def| !def.ini_only() && def.in_profiles()) {
            assert_ne!(shared.contains(def.key), table::NOT_SHARED.contains(&def.key), "{}", def.key);
            if let Some(row) = ROWS.iter().find(|row| row.1 == def.key) {
                for choice in def.choices {
                    assert!(row.2.contains(&choice.text), "{} {}", def.key, choice.text);
                }
            }
        }
        for (key, words) in [
            ("console", config::CONSOLES),
            ("dlssPreset", config::DLSS_PRESETS),
            ("rrPreset", config::RR_PRESETS),
            ("dlssInt8", config::DLSS_INT8_MODES),
        ] {
            let row = ROWS.iter().find(|row| row.1 == key).unwrap();
            assert!(words.iter().all(|word| row.2.contains(word)), "{key}");
        }
    }

    /// Codes that players have: these must read the same for good.
    #[test]
    fn a_code_already_sent_still_reads_the_same() {
        let (launch, values) = picture();
        let sent = "CIDER1-0400A001040G48R0A40KMM0";
        assert_eq!(make(&launch, &values), sent);
        let (got, got_values) = read(sent).unwrap().onto(&LaunchOptions::default(), &Values::new());
        assert_eq!((got, got_values), (launch, values));
    }

    #[test]
    fn every_word_of_every_row_survives_the_way_there_and_back() {
        for &(_, key, words) in ROWS {
            for word in words {
                let (mut launch, mut values) = (LaunchOptions::default(), Values::new());
                if !set_launch(&mut launch, key, word) {
                    values.insert(key.into(), (*word).into());
                }
                let code = make(&launch, &values);
                assert_eq!(read(&code).unwrap().onto(&LaunchOptions::default(), &Values::new()), (launch, values), "{key} {word}");
            }
        }
        // All at once, in a length that a chat takes.
        let settings = ROWS.iter().filter(|row| launch_word(&LaunchOptions::default(), row.1).is_none());
        let values: Values = settings.map(|row| (row.1.into(), row.2[row.2.len() - 1].into())).collect();
        let code = make(&LaunchOptions::default(), &values);
        assert_eq!(read(&code).unwrap().onto(&LaunchOptions::default(), &Values::new()).1, values);
        assert!(code.len() < 500, "{}", code.len());
    }

    #[test]
    fn a_code_is_found_in_a_message_whatever_its_case() {
        let (launch, values) = picture();
        let code = make(&launch, &values);
        for text in [
            code.to_lowercase(),
            format!("try mine: `{code}`, looks great"),
            format!("cider is nice\n{code}\n"),
            format!("CIDER1-0000 was wrong, use {code}"),
            format!("CIDER1-{}", code["CIDER1-".len()..].replace('0', "o").replace('1', "l")),
        ] {
            assert_eq!(read(&text).unwrap(), read(&code).unwrap(), "{text}");
        }
    }

    #[test]
    fn a_slip_is_noticed_and_says_what_is_wrong() {
        let (launch, values) = picture();
        let code = make(&launch, &values);
        let problem = |text: &str| read(text).unwrap_err().to_string();
        let start = "CIDER1-".len();
        for at in start..code.len() {
            for letter in ALPHABET {
                let mut slip = code.clone().into_bytes();
                if slip[at] == *letter {
                    continue;
                }
                slip[at] = *letter;
                assert_eq!(problem(std::str::from_utf8(&slip).unwrap()), "settings-code-broken");
            }
            assert_eq!(problem(&code[..at]), "settings-code-broken");
        }
        assert_eq!(problem(""), "settings-code-none");
        assert_eq!(problem("I drink cider - often"), "settings-code-none");
        assert_eq!(problem("CIDER2-ABCDEF"), "settings-code-newer");
        assert_eq!(problem("CIDER1-"), "settings-code-broken");
        assert_eq!(problem(&"é".repeat(MOST_TEXT)), "settings-code-none");
    }

    #[test]
    fn a_setting_of_a_newer_cider_is_counted_and_the_rest_is_read() {
        let code = |mut bytes: Vec<u8>| {
            bytes.extend(check(&bytes.clone()).to_be_bytes());
            read(&format!("CIDER1-{}", base32(&bytes))).ok()
        };
        // Series X, a word past the end of the next row, and a number past the table.
        let read = code(vec![1, 0, 1, 200, 0x80 | 16, 7, 3]).unwrap();
        assert_eq!(read, Code { values: BTreeMap::from([("console", "series-x")]), newer: 2 });
        for bad in [vec![0, 0], vec![1], vec![0xff, 0xff, 0xff, 0x7f, 0]] {
            assert_eq!(code(bad), None);
        }
    }

    #[test]
    fn only_the_picture_changes_and_the_preview_names_each_change() {
        let (launch, values) = picture();
        let code = read(&make(&launch, &values)).unwrap();
        let mine = LaunchOptions { resolution: "1280x720".into(), vsync: true, dlss_int8: "m-int8".into(), ..LaunchOptions::default() };
        let my_values = Values::from(
            [("frame_rate", "60"), ("menu_key", "f2"), ("upscaler", "fsr"), ("heat_haze", "off")].map(|(k, v)| (k.to_owned(), v.to_owned())),
        );
        let (launch, values) = code.onto(&mine, &my_values);
        assert_eq!((launch.resolution.as_str(), launch.vsync, launch.dlss_int8.as_str()), ("1280x720", true, "off"));
        assert_eq!((values["frame_rate"].as_str(), values["menu_key"].as_str()), ("60", "f2"));
        assert!(!values.contains_key("heat_haze"));

        let preview = code.preview(&mine, &my_values);
        let told: Vec<_> = preview.changes.iter().map(|c| (c.key, c.from.as_str(), c.to.as_str())).collect();
        assert_eq!(told, [
            ("console", "series-s", "series-x"),
            ("dlssInt8", "m-int8", "off"),
            ("rainFix", "on", "off"),
            ("upscaler", "fsr", "dlss"),
            ("upscaler_mode", "default", "quality"),
            ("heat_haze", "off", "default"),
            ("motion_blur", "default", "off"),
            ("manual_mip_bias", "default", "-1"),
        ]);
        assert!(code.preview(&launch, &values).changes.is_empty());
    }
}
