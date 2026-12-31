//! Resolve a repository to a fixed API origin. Read the stable release, and
//! download one of its files only when asked.
use anyhow::{Context, Result, ensure};
use reqwest::{
    blocking::Client,
    header::{ACCEPT, ETAG, IF_NONE_MATCH},
    redirect::Policy,
};
use serde::Deserialize;
use std::{io::Read, time::Duration};

pub(in crate::mods) const MAX_DOWNLOAD: u64 = 512 * 1024 * 1024;
const MAX_METADATA_BYTES: u64 = 2 * 1024 * 1024;
const INVALID: &str = "Use owner/repo or an HTTPS repository URL on github.com or codeberg.org.";
const MALFORMED: &str = "Invalid release metadata.";
pub(in crate::mods) const NO_FILE: &str = "Cider cannot add this one by itself. Its page says how.";
const UNREACHABLE: &str = "The mod's site does not answer.";
const TIMEOUT: &str = "Connection timed out.";
/// How long a download may stand still. One that keeps coming has all the time it needs.
const SILENCE: Duration = Duration::from_secs(60);

#[derive(Deserialize)]
struct Metadata {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
    #[serde(default)]
    body: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(in crate::mods) struct Asset {
    pub name: String,
    pub size: u64,
    #[serde(rename = "browser_download_url")]
    url: String,
    /// GitHub states "sha256:..." for files uploaded since 2025.
    digest: Option<String>,
}

impl Asset {
    pub fn new(name: &str, size: u64, url: &str, sha256: &str) -> Self {
        Self {
            name: name.into(),
            size,
            url: url.into(),
            digest: Some(format!("sha256:{sha256}")),
        }
    }
}

#[derive(Debug)]
pub(in crate::mods) struct Release {
    pub tag: String,
    pub assets: Vec<Asset>,
    /// The author's words about it.
    pub notes: String,
}

struct Repository {
    name: String,
    endpoint: String,
    accept: &'static str,
}

fn repository(input: &str) -> Result<Repository> {
    ensure!(!input.chars().any(char::is_control), INVALID);
    let input = input.trim();
    let (host, repo) = match input.strip_prefix("https://") {
        Some(url) => url.split_once('/').context(INVALID)?,
        None => ("github.com", input),
    };
    let host = host.to_ascii_lowercase();
    let repo = repo.strip_suffix('/').unwrap_or(repo);
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    let (owner, project) = repo.split_once('/').context(INVALID)?;
    let valid = |part: &str| {
        (1..=100).contains(&part.len())
            && !matches!(part, "." | "..")
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
    };
    ensure!(
        valid(owner) && valid(project) && !project.to_ascii_lowercase().ends_with(".git"),
        INVALID
    );
    let (name, api, accept) =
        match host.as_str() {
            "github.com" => {
                ensure!(
                    owner.len() <= 39
                        && owner.split('-').all(|part| !part.is_empty()
                            && part.bytes().all(|c| c.is_ascii_alphanumeric())),
                    INVALID
                );
                (
                    repo.to_owned(),
                    "https://api.github.com/repos",
                    "application/vnd.github+json",
                )
            }
            "git.vodka.build" | "codeberg.org" => {
                ensure!(owner.bytes().any(|c| c.is_ascii_alphanumeric()), INVALID);
                let api = if host == "git.vodka.build" {
                    "https://git.vodka.build/api/v1/repos"
                } else {
                    "https://codeberg.org/api/v1/repos"
                };
                (format!("https://{host}/{repo}"), api, "application/json")
            }
            _ => anyhow::bail!(INVALID),
        };
    Ok(Repository {
        name,
        endpoint: format!("{api}/{repo}/releases/latest"),
        accept,
    })
}

pub(in crate::mods) fn normalize_repo(input: &str) -> Result<String> {
    Ok(repository(input)?.name)
}

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Legal,
    Missing,
    Throttled,
    Timeout,
    Unavailable,
}

impl Failure {
    fn message(&self) -> &'static str {
        match self {
            Self::Legal => "The site may not show this for legal reasons (HTTP 451).",
            Self::Missing => "This mod has no finished public version yet.",
            Self::Throttled => "The site has had too many requests. Wait a while and try again.",
            Self::Timeout => TIMEOUT,
            Self::Unavailable => "Repository unavailable.",
        }
    }
}

fn status(code: u16, limited: bool) -> Result<(), Failure> {
    match code {
        200 => Ok(()),
        451 => Err(Failure::Legal),
        404 => Err(Failure::Missing),
        429 => Err(Failure::Throttled),
        403 if limited => Err(Failure::Throttled),
        408 | 504 => Err(Failure::Timeout),
        _ => Err(Failure::Unavailable),
    }
}

fn host(repo: &str) -> &str {
    repo.strip_prefix("https://")
        .and_then(|r| r.split('/').next())
        .unwrap_or("github.com")
}

/// The repository's page, and the site it is on.
pub(in crate::mods) fn page(repo: &str) -> Result<(String, String)> {
    let name = repository(repo)?.name;
    let host = host(&name).to_owned();
    let page = if name.starts_with("https://") {
        name
    } else {
        format!("https://github.com/{name}")
    };
    Ok((page, host))
}

/// Files come from the repository's own host. GitHub hands over to its storage.
fn download_allowed(url: &reqwest::Url, host: &str) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some_and(|h| {
            h == host || (host == "github.com" && h.ends_with(".githubusercontent.com"))
        })
}

/// The client packs its own error into the one for reading.
fn timed_out(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::TimedOut
        || error
            .get_ref()
            .and_then(|e| e.downcast_ref::<reqwest::Error>())
            .is_some_and(reqwest::Error::is_timeout)
}

/// `progress` hears how many bytes arrived.
pub(in crate::mods) fn download(
    repo: &str,
    asset: &Asset,
    progress: &dyn Fn(u64),
) -> Result<Vec<u8>> {
    let name = repository(repo)?.name;
    let host = host(&name).to_owned();
    let url = reqwest::Url::parse(&asset.url).map_err(|_| anyhow::anyhow!(MALFORMED))?;
    ensure!(download_allowed(&url, &host), MALFORMED);
    ensure!(
        (1..=MAX_DOWNLOAD).contains(&asset.size),
        "The download is too large."
    );
    let failed = |timeout: bool| anyhow::anyhow!(if timeout { TIMEOUT } else { UNREACHABLE });
    let response = Client::builder()
        .https_only(true)
        .referer(false)
        .redirect(Policy::custom(move |attempt| {
            if attempt.previous().len() <= 5 && download_allowed(attempt.url(), &host) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .connect_timeout(Duration::from_secs(8))
        // The client counts it anew for the answer and for every read.
        .timeout(SILENCE)
        .user_agent(concat!("Cider-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()
        .and_then(|client| client.get(url).send())
        .map_err(|e| failed(e.is_timeout()))?;
    status(response.status().as_u16(), false).map_err(|e| anyhow::anyhow!(e.message()))?;
    let mut bytes = Vec::new();
    let mut response = response.take(asset.size + 1);
    loop {
        let read = response
            .by_ref()
            .take(1 << 20)
            .read_to_end(&mut bytes)
            .map_err(|e| failed(timed_out(&e)))?;
        if read == 0 {
            break;
        }
        progress(bytes.len() as u64);
    }
    verify(asset, &bytes)?;
    Ok(bytes)
}

fn verify(asset: &Asset, bytes: &[u8]) -> Result<()> {
    let intact = bytes.len() as u64 == asset.size
        && asset
            .digest
            .as_deref()
            .and_then(|d| d.strip_prefix("sha256:"))
            .is_none_or(|expected| {
                expected.eq_ignore_ascii_case(&super::super::install::sha256(bytes))
            });
    ensure!(intact, "The download is damaged. Try again.");
    Ok(())
}

type Answer = (Vec<u8>, Option<String>);

/// One request, without redirects or retries. `None` when `tag` still names the current content.
fn ask(url: &str, accept: &str, tag: Option<&str>, limit: u64) -> Result<Option<Answer>> {
    let failed = |timeout: bool| anyhow::anyhow!(if timeout { TIMEOUT } else { UNREACHABLE });
    let client = Client::builder()
        .https_only(true)
        .referer(false)
        .redirect(Policy::none())
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(if limit > MAX_METADATA_BYTES {
            90
        } else {
            15
        }))
        .user_agent(concat!("Cider-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| failed(false))?;
    let mut request = client.get(url).header(ACCEPT, accept);
    if let Some(tag) = tag {
        request = request.header(IF_NONE_MATCH, tag);
    }
    let response = request.send().map_err(|e| failed(e.is_timeout()))?;
    if tag.is_some() && response.status().as_u16() == 304 {
        return Ok(None);
    }
    let headers = response.headers();
    let limited = headers
        .get("x-ratelimit-remaining")
        .is_some_and(|v| v == "0")
        || headers.contains_key("retry-after");
    status(response.status().as_u16(), limited).map_err(|e| anyhow::anyhow!(e.message()))?;
    let tag = headers
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .filter(|v| v.len() < 200)
        .map(str::to_owned);
    let mut bytes = Vec::new();
    response
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| failed(timed_out(&e)))?;
    ensure!(bytes.len() as u64 <= limit, MALFORMED);
    Ok(Some((bytes, tag)))
}

/// A public list of mods. The caller names the address.
pub(in crate::mods) fn list(url: &str, tag: Option<&str>, limit: u64) -> Result<Option<Answer>> {
    ask(url, "application/json", tag, limit)
}

pub(in crate::mods) fn readme(repo: &str) -> Result<String> {
    let name = repository(repo)?.name;
    let url = match name.strip_prefix("https://codeberg.org/") {
        Some(path) => format!("https://codeberg.org/{path}/raw/HEAD/README.md"),
        None => format!("https://raw.githubusercontent.com/{name}/HEAD/README.md"),
    };
    let (bytes, _) = ask(&url, "text/plain", None, 512 * 1024)?.context(MALFORMED)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub(in crate::mods) fn latest(repo: &str) -> Result<Release> {
    // Revalidate even a hand-edited registry.
    let repo = repository(repo)?;
    parse(
        &ask(&repo.endpoint, repo.accept, None, MAX_METADATA_BYTES)?
            .context(MALFORMED)?
            .0,
    )
}

/// The newest release that `fits`. Authors who only publish test versions have no "latest" one,
/// so those count when there is nothing else.
pub(in crate::mods) fn newest(repo: &str, fits: impl Fn(&Asset) -> bool) -> Result<Release> {
    pick_newest(&releases(repo)?, fits)
}

fn releases(repo: &str) -> Result<Vec<u8>> {
    let repo = repository(repo)?;
    let url = repo
        .endpoint
        .replace("/releases/latest", "/releases?per_page=10&limit=10");
    Ok(ask(&url, repo.accept, None, 2 * MAX_METADATA_BYTES)?
        .context(MALFORMED)?
        .0)
}

/// What a mod's page needs: the author's words about the newest release, and whether any
/// release has a file that `fits`.
pub(in crate::mods) fn look(repo: &str, fits: impl Fn(&Asset) -> bool) -> Result<(String, bool)> {
    let bytes = releases(repo)?;
    let notes = pick_newest(&bytes, |_| true).map_or_else(|_| String::new(), |r| r.notes);
    Ok((notes, usable(&bytes, fits)?))
}

fn usable(bytes: &[u8], fits: impl Fn(&Asset) -> bool) -> Result<bool> {
    match pick_newest(bytes, fits) {
        Ok(_) => Ok(true),
        Err(e) if e.to_string() == NO_FILE => Ok(false),
        Err(e) => Err(e),
    }
}

fn pick_newest(bytes: &[u8], fits: impl Fn(&Asset) -> bool) -> Result<Release> {
    let all: Vec<Metadata> =
        serde_json::from_slice(bytes).map_err(|_| anyhow::anyhow!(MALFORMED))?;
    let mut usable: Vec<_> = all
        .into_iter()
        .filter(|r| {
            !r.draft
                && !r.tag_name.trim().is_empty()
                && r.tag_name.len() <= 255
                && !r.tag_name.chars().any(char::is_control)
        })
        .filter(|r| r.assets.iter().any(&fits))
        .collect();
    // Stable sort: the host lists them newest first.
    usable.sort_by_key(|r| r.prerelease);
    let first = usable.into_iter().next().context(NO_FILE)?;
    Ok(Release {
        tag: first.tag_name,
        assets: first.assets,
        notes: first.body.unwrap_or_default(),
    })
}

fn parse(bytes: &[u8]) -> Result<Release> {
    ensure!(bytes.len() as u64 <= MAX_METADATA_BYTES, MALFORMED);
    let metadata: Metadata =
        serde_json::from_slice(bytes).map_err(|_| anyhow::anyhow!(MALFORMED))?;
    let tag = metadata.tag_name;
    ensure!(
        !metadata.draft
            && !metadata.prerelease
            && !tag.trim().is_empty()
            && tag.len() <= 255
            && !tag.chars().any(char::is_control),
        MALFORMED
    );
    Ok(Release {
        tag,
        assets: metadata.assets,
        notes: metadata.body.unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_tag_even_when_the_release_has_no_assets() {
        let bytes = br#"{"tag_name":"v2.0.0","draft":false,"prerelease":false,"assets":[]}"#;
        assert_eq!(parse(bytes).unwrap().tag, "v2.0.0");
        assert!(parse(br#"{"tag_name":"v3","draft":false,"prerelease":true}"#).is_err());
        assert!(parse(br#"{"tag_name":"","draft":false,"prerelease":false}"#).is_err());
        assert!(parse(&vec![b' '; MAX_METADATA_BYTES as usize + 1]).is_err());
    }

    #[test]
    fn a_mod_without_a_fitting_file_is_told_from_a_broken_answer() {
        let list = br#"[{"tag_name":"v1","draft":false,"prerelease":false,
            "assets":[{"name":"setup.exe","size":1,"browser_download_url":"https://github.com/x"}]}]"#;
        assert!(!usable(list, |a| a.name.ends_with(".zip")).unwrap());
        assert!(usable(list, |a| a.name.ends_with(".exe")).unwrap());
        assert!(!usable(b"[]", |_| true).unwrap());
        assert!(usable(b"<html>", |_| true).is_err());
    }

    /// The limit is for silence: a slow download is not cut off, a dead one is noticed.
    #[test]
    fn a_download_may_take_longer_than_the_time_limit_while_it_keeps_coming() {
        use std::{io::Write, net::TcpListener, thread::sleep};
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = server.local_addr().unwrap();
        std::thread::spawn(move || {
            for (stream, stalls) in server.incoming().zip([false, true]) {
                let mut stream = stream.unwrap();
                let _ = stream.read(&mut [0; 2048]);
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\n");
                for _ in 0..6 {
                    let _ = stream.write_all(b"x");
                    sleep(Duration::from_millis(if stalls { 2000 } else { 250 }));
                }
            }
        });
        for complete in [true, false] {
            let client = Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(1))
                .build()
                .unwrap();
            let mut answer = client.get(format!("http://{at}")).send().unwrap();
            let mut bytes = Vec::new();
            match answer.read_to_end(&mut bytes) {
                Ok(_) => assert!(complete && bytes == b"xxxxxx"),
                Err(e) => assert!(!complete && timed_out(&e)),
            }
        }
    }

    #[test]
    fn the_newest_usable_release_comes_first_and_test_versions_last() {
        let release = |tag: &str, pre: bool, file: &str| {
            serde_json::json!({
                "tag_name": tag, "draft": false, "prerelease": pre, "body": "notes",
                "assets": [{"name": file, "size": 1, "browser_download_url": "https://github.com/x"}],
            })
        };
        let bytes = |list: &[serde_json::Value]| serde_json::to_vec(list).unwrap();
        let zip = |a: &Asset| a.name.ends_with(".zip");
        let list = [
            release("v4", true, "a.zip"),
            release("v3", false, "a.exe"),
            release("v2", false, "a.zip"),
            release("v1", false, "a.zip"),
        ];
        assert_eq!(pick_newest(&bytes(&list), zip).unwrap().tag, "v2");
        assert_eq!(pick_newest(&bytes(&list[..2]), zip).unwrap().tag, "v4");
        assert!(pick_newest(&bytes(&list[1..2]), zip).is_err());
        assert!(pick_newest(b"{}", zip).is_err());
    }

    #[test]
    fn accepts_names_or_github_urls_but_not_other_hosts_or_paths() {
        assert_eq!(
            normalize_repo("https://github.com/alice/mod.git/").unwrap(),
            "alice/mod"
        );
        assert!(normalize_repo("https://example.com/alice/mod").is_err());
        assert!(normalize_repo("alice/mod/releases").is_err());
        assert!(normalize_repo("alice/..").is_err());
    }

    #[test]
    fn normalizes_only_supported_origins_and_revalidates_stored_links() {
        for host in ["git.vodka.build", "codeberg.org"] {
            let url = format!("https://{host}/my_team/mod.v2");
            let normalized = normalize_repo(&format!("{url}.git/")).unwrap();
            assert_eq!(normalized, url);
            assert_eq!(
                repository(&normalized).unwrap().endpoint,
                format!("https://{host}/api/v1/repos/my_team/mod.v2/releases/latest")
            );
        }
        assert_eq!(
            repository("a/b").unwrap().endpoint,
            "https://api.github.com/repos/a/b/releases/latest"
        );
        for bad in [
            "https://github.com.example/a/b",
            "http://git.vodka.build/a/b",
            "https://git.vodka.build@other.org/a/b",
            "https://github.com:443/a/b",
            "https://codeberg.org/a/../b",
            "https://git.vodka.build/a/b?x",
            "a/b#v",
            "a/%2e%2e",
            "a/b.git.git",
            "a/b//",
            "a/b\n",
            "a/\\b",
            "/b",
            "a/",
            "a--b/c",
        ] {
            assert!(normalize_repo(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn downloads_stay_on_the_repository_host_and_match_what_it_stated() {
        let ok = |url: &str, host: &str| download_allowed(&reqwest::Url::parse(url).unwrap(), host);
        assert!(ok(
            "https://github.com/a/b/releases/download/v1/x.asi",
            "github.com"
        ));
        assert!(ok(
            "https://release-assets.githubusercontent.com/x",
            "github.com"
        ));
        assert!(ok(
            "https://codeberg.org/a/b/releases/download/v1/x.asi",
            "codeberg.org"
        ));
        for (url, host) in [
            ("http://github.com/a/b/x.asi", "github.com"),
            ("https://github.com:444/a", "github.com"),
            ("https://user@github.com/a", "github.com"),
            ("https://evilgithubusercontent.com/x", "github.com"),
            ("https://github.com.example/x", "github.com"),
            (
                "https://release-assets.githubusercontent.com/x",
                "codeberg.org",
            ),
        ] {
            assert!(!ok(url, host), "{url}");
        }
        let mut asset = Asset {
            name: "x.asi".into(),
            size: 3,
            url: String::new(),
            digest: None,
        };
        assert!(verify(&asset, b"abc").is_ok());
        assert!(verify(&asset, b"ab").is_err());
        asset.digest =
            Some("sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD".into());
        assert!(verify(&asset, b"abc").is_ok());
        assert!(verify(&asset, b"abd").is_err());
        assert_eq!(
            page("a/b").unwrap(),
            ("https://github.com/a/b".into(), "github.com".into())
        );
        assert_eq!(page("https://codeberg.org/a/b").unwrap().1, "codeberg.org");
    }

    #[test]
    fn blocked_and_failed_checks_cannot_be_successful_releases() {
        assert_eq!(status(451, true), Err(Failure::Legal));
        assert!(Failure::Legal.message().contains("451"));
        assert_eq!(status(403, false), Err(Failure::Unavailable));
        assert_eq!(status(403, true), Err(Failure::Throttled));
        assert_eq!(status(429, false), Err(Failure::Throttled));
        assert_eq!(status(404, false), Err(Failure::Missing));
        assert_eq!(status(504, false), Err(Failure::Timeout));
        assert_eq!(status(302, false), Err(Failure::Unavailable));
        assert_eq!(status(200, false), Ok(()));
        assert!(parse(b"{}").is_err());
        assert!(parse(br#"{"tag_name":"v2","draft":true,"prerelease":false}"#).is_err());
    }
}
