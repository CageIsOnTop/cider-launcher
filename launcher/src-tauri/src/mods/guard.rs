//! Ask Microsoft Defender about a download before it is opened.
//! Adapted from Palm by signup098ezxs (MIT, see third-party/palm).
use std::path::Path;

/// Neither answer without a threat is proof of safety.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Answer {
    Threat(String),
    Nothing,
    /// Defender is off or replaced by another antivirus, which then guards the files itself.
    Silent,
}

/// Scan a copy under a name of its own, where no exclusion made for another file applies.
#[cfg(windows)]
pub(super) fn scan(bytes: &[u8]) -> Answer {
    use std::{os::windows::process::CommandExt, process::Command};
    const NO_WINDOW: u32 = 0x0800_0000;
    const VIRUS_INFECTED: i32 = 225;
    let Ok(dir) = tempfile::tempdir() else {
        return Answer::Silent;
    };
    let copy = dir.path().join("check.bin");
    // Windows closes a file it takes for a threat before anyone can read it.
    let blocked = |e: std::io::Error| match e.raw_os_error() {
        Some(VIRUS_INFECTED) => Answer::Threat(String::new()),
        _ => Answer::Silent,
    };
    if let Err(e) = std::fs::write(&copy, bytes) {
        return blocked(e);
    }
    let Some(tool) = std::env::var_os("ProgramFiles")
        .map(|p| Path::new(&p).join(r"Windows Defender\MpCmdRun.exe"))
    else {
        return Answer::Silent;
    };
    // It only answers. The copy is ours to remove.
    let output = Command::new(tool)
        .args(["-Scan", "-ScanType", "3", "-DisableRemediation", "-File"])
        .arg(&copy)
        .creation_flags(NO_WINDOW)
        .output();
    let intact = std::fs::metadata(&copy).is_ok_and(|m| m.len() == bytes.len() as u64);
    match output {
        Ok(out) => verdict(
            out.status.code(),
            &String::from_utf8_lossy(&out.stdout),
            intact,
        ),
        Err(_) if !intact => Answer::Threat(String::new()),
        Err(_) => Answer::Silent,
    }
}

#[cfg(not(windows))]
pub(super) fn scan(_: &[u8]) -> Answer {
    Answer::Silent
}

/// Exit code 2 also means that the scan failed, so only a named threat counts.
/// A copy that is gone or cut short was taken away as one.
#[cfg_attr(not(windows), allow(dead_code))]
fn verdict(code: Option<i32>, report: &str, intact: bool) -> Answer {
    let named = report.lines().find_map(|line| {
        Some(
            line.trim()
                .strip_prefix("Threat")?
                .trim_start()
                .strip_prefix(':')?
                .trim()
                .to_owned(),
        )
    });
    match (code, named) {
        (Some(2), Some(name)) => Answer::Threat(name),
        (_, name) if !intact => Answer::Threat(name.unwrap_or_default()),
        (Some(0), _) => Answer::Nothing,
        _ => Answer::Silent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_named_threat_or_a_removed_copy_is_a_threat() {
        let found = "Scan finished.\r\nThreat information\r\nThreat                  : Trojan:Win32/Wacatac.B!ml\r\nResources : 4 total";
        let named = Answer::Threat("Trojan:Win32/Wacatac.B!ml".into());
        assert_eq!(verdict(Some(2), found, true), named);
        assert_eq!(verdict(Some(0), found, false), named);
        assert_eq!(verdict(Some(0), "", false), Answer::Threat(String::new()));
        assert_eq!(verdict(Some(0), "found no threats", true), Answer::Nothing);
        assert_eq!(
            verdict(Some(2), "CmdTool: Failed with hr = 0x80508023", true),
            Answer::Silent
        );
        assert_eq!(verdict(None, "", true), Answer::Silent);
    }

    /// Whatever guards this PC, an ordinary file is never a threat.
    #[test]
    fn an_ordinary_file_passes() {
        assert!(!matches!(scan(b"speed = 1"), Answer::Threat(_)));
    }
}
