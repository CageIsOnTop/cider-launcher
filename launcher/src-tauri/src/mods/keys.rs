//! Keys that mods name in their settings files or listings, so two mods on one key can be
//! pointed out. Keys fixed inside a mod's code stay unknown.
//! Adapted from Palm by signup098ezxs (MIT, see third-party/palm).
use std::sync::LazyLock;

use regex::Regex;

/// Larger files hold data or translations, not a handful of options.
pub(super) const MAX_SETTINGS: u64 = 64 * 1024;

static LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^"?([A-Za-z_][\w .-]*?)"?\s*[=:]\s*(.+)$"#).unwrap());
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+(?:;|#|//).*$").unwrap());
/// `toggleKey`, `menu_hotkey`, `overlay_vk`, but not `monkey` or `keyword`.
static NAMES_KEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|[_ .-])(?i:key|keys|hotkey|hotkeys|keybind|keybinds|bind|vk)(?:$|[_ .\d-])|(?:Key|Hotkey|HotKey|Keybind|KeyBind|Bind|VK)(?:$|[A-Z_\d])").unwrap()
});
static NOT_KEYBOARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)pad|controller|button|joystick|wheel|mouse").unwrap());
static ENDS_IN_KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[_ .-])(?i:hot)?(?i:key|vk)$|(?:Key|VK)$").unwrap());

/// Menus use these while they are open, and letters often count in one situation only.
fn ordinary(key: &str) -> bool {
    key.chars().count() == 1
        || [
            "Up",
            "Down",
            "Left",
            "Right",
            "Enter",
            "Esc",
            "Space",
            "Backspace",
            "Tab",
        ]
        .contains(&key)
}

fn from_code(vk: u32) -> Option<String> {
    Some(match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk)?.to_string(),
        0x60..=0x69 => format!("Num {}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => match vk {
            0x08 => "Backspace",
            0x09 => "Tab",
            0x0D => "Enter",
            0x13 => "Pause",
            0x1B => "Esc",
            0x20 => "Space",
            0x21 => "Page Up",
            0x22 => "Page Down",
            0x23 => "End",
            0x24 => "Home",
            0x25 => "Left",
            0x26 => "Up",
            0x27 => "Right",
            0x28 => "Down",
            0x2D => "Insert",
            0x2E => "Delete",
            0x6A => "Num *",
            0x6B => "Num +",
            0x6D => "Num -",
            0x6E => "Num .",
            0x6F => "Num /",
            _ => return None,
        }
        .into(),
    })
}

fn one(word: &str) -> Option<String> {
    let word = word.trim().to_ascii_uppercase();
    if let Some(hex) = word.strip_prefix("0X") {
        return from_code(u32::from_str_radix(hex, 16).ok()?);
    }
    let word = word
        .strip_prefix("VK_")
        .unwrap_or(&word)
        .replace([' ', '_'], "");
    if let Some(n) = word.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()) {
        return (1..=24).contains(&n).then(|| format!("F{n}"));
    }
    if let Some(n) = word
        .strip_prefix("NUMPAD")
        .or(word.strip_prefix("NUM"))
        .and_then(|n| n.parse::<u32>().ok())
    {
        return (n <= 9).then(|| format!("Num {n}"));
    }
    from_code(match word.as_str() {
        "INSERT" | "INS" => 0x2D,
        "DELETE" | "DEL" => 0x2E,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" | "PGUP" | "PRIOR" => 0x21,
        "PAGEDOWN" | "PGDN" | "NEXT" => 0x22,
        "PAUSE" => 0x13,
        "MULTIPLY" | "NUMMULTIPLY" | "NUMPADMULTIPLY" => 0x6A,
        "ADD" | "NUMPLUS" | "NUMADD" | "NUMPADADD" => 0x6B,
        "SUBTRACT" | "NUMMINUS" | "NUMSUBTRACT" | "NUMPADSUBTRACT" => 0x6D,
        "DECIMAL" | "NUMPADDECIMAL" => 0x6E,
        "DIVIDE" | "NUMDIVIDE" | "NUMPADDIVIDE" => 0x6F,
        // A bare number may be a key code or the key itself, so it is left out.
        _ if word.len() == 1 && word.as_bytes()[0].is_ascii_uppercase() => {
            u32::from(word.as_bytes()[0])
        }
        _ => return None,
    })
}

/// `Ctrl+F7`, `0x75`, `VK_F5` and `Insert` in one spelling each. None for keys that say nothing.
pub(super) fn known(value: &str) -> Option<String> {
    let mut parts: Vec<_> = value.split('+').map(str::trim).collect();
    let key = one(parts.pop()?)?;
    let (mut ctrl, mut shift, mut alt) = (false, false, false);
    for part in parts {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "lctrl" | "rctrl" => ctrl = true,
            "shift" | "lshift" | "rshift" => shift = true,
            "alt" | "lalt" | "ralt" => alt = true,
            _ => return None,
        }
    }
    if !ctrl && !alt && ordinary(&key) {
        return None;
    }
    let held = [(ctrl, "Ctrl+"), (shift, "Shift+"), (alt, "Alt+")];
    Some(
        held.iter()
            .filter(|(on, _)| *on)
            .map(|(_, name)| *name)
            .collect::<String>()
            + &key,
    )
}

/// A key code as a plain number: `119` is F8. Only an option that ends in `key` has one,
/// and only above 32, so that a count or a delay is not taken for a key.
fn number(value: &str) -> Option<String> {
    if value.len() < 2 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value
        .parse()
        .ok()
        .filter(|n| *n > 0x20)
        .and_then(from_code)
        .filter(|key| !ordinary(key))
}

/// Every key the text of a settings file states, once each.
pub(super) fn read(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut in_keys = false;
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if let Some(head) = line.strip_prefix('[') {
            let head = head.trim_end_matches(']');
            in_keys = NAMES_KEY.is_match(head) || head.to_ascii_lowercase().contains("keyboard");
            continue;
        }
        if line.starts_with([';', '#', '/']) {
            continue;
        }
        let Some(parts) = LINE.captures(line) else {
            continue;
        };
        let value = COMMENT.replace(&parts[2], "");
        let value = value.trim().trim_end_matches(',').trim_matches(['"', '\'']);
        let name = &parts[1];
        let Some(key) =
            known(value).or_else(|| number(value).filter(|_| ENDS_IN_KEY.is_match(name)))
        else {
            continue;
        };
        // "F3" is a key whatever the option is called. "End" needs a name that says so.
        let clear = !value.to_ascii_lowercase().starts_with("0x")
            && key
                .rsplit('+')
                .next()
                .is_some_and(|k| k.starts_with('F') && k.len() > 1);
        if !NOT_KEYBOARD.is_match(name)
            && (clear || in_keys || NAMES_KEY.is_match(name))
            && !found.contains(&key)
        {
            found.push(key);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_keys_and_not_other_options() {
        let ini = "\u{feff}; F1 opens help\n[Main]\nToggleKey = VK_F5 ; menu\nmonkey = End\nmenu_vk=0x77\nOverlay = F3\ndelay = 119\nHotkey=119\n\
                   PadButton = F9\nspeed = 5\n[Keys]\nopen = Insert\nup = Up\nuse = E\nboth = ctrl + shift + f8\n";
        assert_eq!(read(ini), ["F5", "F8", "F3", "Insert", "Ctrl+Shift+F8"]);
        assert_eq!(
            read("{\n  \"menuKey\": \"F4\",\n  \"count\": 113\n}"),
            ["F4"]
        );
        assert!(read("").is_empty());
    }

    #[test]
    fn one_spelling_for_each_key() {
        for (value, key) in [
            ("PageUp", "Page Up"),
            ("page up", "Page Up"),
            ("f4", "F4"),
            ("Ctrl+F7", "Ctrl+F7"),
            ("Shift+Ctrl+L", "Ctrl+Shift+L"),
            ("NUMPAD5", "Num 5"),
        ] {
            assert_eq!(known(value).as_deref(), Some(key), "{value}");
        }
        for none in ["T", "\\", "Mouse2", "F99", "Up", "", "+"] {
            assert_eq!(known(none), None, "{none}");
        }
    }
}
