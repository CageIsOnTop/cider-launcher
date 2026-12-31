//! Read a download into memory. The first bytes decide the format, never the name.
//! Nothing here writes, runs or loads what an archive holds.
use std::{
    io::{Cursor, Read},
    path::{Component, Path},
};

use anyhow::{Context, Result, ensure};

use super::place::UNPLACED;

const BROKEN: &str =
    "Cider could not open this archive. Unpack it yourself and add the ZIP or mod file.";
const TOO_LARGE: &str = "The download is too large.";
const MAX_FILES: usize = 20_000;
/// Enough for texture and sound mods, and small enough to hold in memory.
const MAX_TOTAL: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    /// Relative, with forward slashes.
    pub path: String,
    pub bytes: Vec<u8>,
}

pub(super) fn is_archive(name: &str) -> bool {
    ["zip", "7z", "rar"]
        .iter()
        .any(|ext| super::ext_is(name, ext))
}

pub(super) fn open(name: &str, bytes: Vec<u8>) -> Result<Vec<Entry>> {
    if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        return read_zip(bytes);
    }
    if bytes.starts_with(b"7z\xbc\xaf\x27\x1c") || bytes.starts_with(b"Rar!\x1a\x07") {
        return read_zip(as_zip(&bytes)?);
    }
    ensure!(!is_archive(name), BROKEN);
    Ok(vec![Entry {
        path: name.to_owned(),
        bytes,
    }])
}

fn relative(path: &Path) -> Result<Option<String>> {
    let mut parts = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => (),
            Component::Normal(name) => parts.push(
                name.to_str()
                    .filter(|n| super::safe_name(n))
                    .context(UNPLACED)?,
            ),
            _ => anyhow::bail!(UNPLACED),
        }
    }
    Ok((!parts.is_empty()).then(|| parts.join("/")))
}

fn read_zip(bytes: Vec<u8>) -> Result<Vec<Entry>> {
    let broken = |_| anyhow::anyhow!(BROKEN);
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(broken)?;
    ensure!(archive.len() <= MAX_FILES, TOO_LARGE);
    let mut files = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut total = 0;
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(broken)?;
        if entry.is_dir() {
            continue;
        }
        ensure!(!entry.is_symlink(), UNPLACED);
        // Some tools write backslashes. `Path` splits those on Windows only.
        let Some(path) = relative(Path::new(&entry.name().replace('\\', "/")))? else {
            continue;
        };
        // Declared sizes can lie, so count what was read.
        let mut bytes = Vec::new();
        entry
            .take(MAX_TOTAL - total + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| anyhow::anyhow!(BROKEN))?;
        total += bytes.len() as u64;
        ensure!(total <= MAX_TOTAL, TOO_LARGE);
        ensure!(seen.insert(path.to_lowercase()), UNPLACED);
        files.push(Entry { path, bytes });
    }
    Ok(files)
}

/// Windows 11 comes with libarchive as `tar.exe`. It rewrites a 7Z or RAR as a ZIP
/// on its output, so both formats pass the same checks and no file is unpacked.
/// It notices a RAR that is cut short, but not one with a wrong checksum inside, and it
/// fails on names outside the system's own character set.
#[cfg(windows)]
fn as_zip(bytes: &[u8]) -> Result<Vec<u8>> {
    use std::{
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    const NO_WINDOW: u32 = 0x0800_0000;
    let root = std::env::var_os("SystemRoot").context(BROKEN)?;
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("mod.bin");
    std::fs::write(&source, bytes)?;
    let mut argument = std::ffi::OsString::from("@");
    argument.push(&source);
    let mut child = Command::new(Path::new(&root).join("System32").join("tar.exe"))
        .args([
            "-cf",
            "-",
            "--format=zip",
            "--options",
            "zip:compression=store,zip:hdrcharset=UTF-8",
        ])
        .arg(argument)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(NO_WINDOW)
        .spawn()
        .context(BROKEN)?;
    let mut zip = Vec::new();
    // Room for the headers of every file on top of the data.
    let limit = MAX_TOTAL + 64 * 1024 * 1024;
    let read = child
        .stdout
        .take()
        .context(BROKEN)?
        .take(limit + 1)
        .read_to_end(&mut zip);
    if read.is_err() || zip.len() as u64 > limit {
        let _ = child.kill();
        let _ = child.wait();
        anyhow::bail!(TOO_LARGE);
    }
    ensure!(child.wait()?.success(), BROKEN);
    Ok(zip)
}

#[cfg(not(windows))]
fn as_zip(_: &[u8]) -> Result<Vec<u8>> {
    anyhow::bail!(BROKEN)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::io::Write;

    pub fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in files {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn crc(bytes: &[u8]) -> [u8; 4] {
        let mut crc = !0u32;
        for byte in bytes {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
            }
        }
        (!crc).to_le_bytes()
    }

    /// RAR 5 with one stored file. Names and data stay below 100 bytes.
    fn rar(name: &str, data: &[u8]) -> Vec<u8> {
        let block = |body: Vec<u8>| {
            let sized = [vec![body.len() as u8], body].concat();
            [crc(&sized).to_vec(), sized].concat()
        };
        let mut file = vec![2, 2, data.len() as u8, 4, data.len() as u8, 0x20];
        file.extend(crc(data));
        file.extend([0, 0, name.len() as u8]);
        file.extend(name.as_bytes());
        [
            b"Rar!\x1a\x07\x01\0".to_vec(),
            block(vec![1, 0, 0]),
            block(file),
            data.to_vec(),
            block(vec![5, 0, 0]),
        ]
        .concat()
    }

    #[test]
    fn reads_folders_and_single_files_and_refuses_escapes() {
        let files = open(
            "a.zip",
            zip(&[("Pack/mods/x.asi", b"1"), ("./b.txt", b"2")]),
        )
        .unwrap();
        assert_eq!(
            files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
            ["Pack/mods/x.asi", "b.txt"]
        );
        assert_eq!(open("x.asi", b"MZ".to_vec()).unwrap()[0].path, "x.asi");
        for bad in [
            "../x.asi",
            "/x.asi",
            "C:/x.asi",
            "a/../../x",
            "nul.txt",
            "a:b",
        ] {
            assert!(open("a.zip", zip(&[(bad, b"1")])).is_err(), "{bad}");
        }
        assert!(open("a.zip", zip(&[("x.asi", b"1"), ("X.ASI", b"2")])).is_err());
        assert!(open("a.zip", b"<html>".to_vec()).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn windows_opens_rar_and_7z_through_the_same_checks() {
        let files = open("x.rar", rar("mods/r.ini", b"key=F5")).unwrap();
        assert_eq!(
            files,
            [Entry {
                path: "mods/r.ini".into(),
                bytes: b"key=F5".to_vec()
            }]
        );
        assert!(open("x.rar", rar("../r.ini", b"key=F5")).is_err());
        assert!(
            open("x.rar", rar("車.ini", b"key=F5")).is_err(),
            "refused, never half read"
        );
        let whole = rar("r.ini", b"key=F5");
        assert!(
            open("x.rar", whole[..whole.len() - 10].to_vec()).is_err(),
            "an unfinished download"
        );

        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("in/plugins")).unwrap();
        std::fs::write(dir.path().join("in/plugins/Größe.ini"), b"seven").unwrap();
        let tar = Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32/tar.exe");
        let made = std::process::Command::new(tar)
            .args(["--format=7zip", "-cf", "x.7z", "-C", "in", "plugins"])
            .current_dir(dir.path())
            .status()
            .unwrap();
        assert!(made.success());
        let files = open("x.7z", std::fs::read(dir.path().join("x.7z")).unwrap()).unwrap();
        assert_eq!(
            files,
            [Entry {
                path: "plugins/Größe.ini".into(),
                bytes: b"seven".to_vec()
            }]
        );
    }
}
