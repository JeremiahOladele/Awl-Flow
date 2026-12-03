//! Updates from GitHub Releases (AWL_100.md): the Update Awl command and the
//! sign-in prompt. The rules (versions, which asset, digest, skip file,
//! when to prompt) are pure and tested; the network work runs on a worker
//! thread that wakes the overlay once per status.
use std::path::{Path, PathBuf};
use std::sync::mpsc;

pub const LATEST: &str = "https://api.github.com/repos/JeremiahOladele/Awl-Flow/releases/latest";
pub const DOWNLOAD_PREFIX: &str = "https://github.com/JeremiahOladele/Awl-Flow/releases/download/";
const JSON_CAP: usize = 1024 * 1024;
const SETUP_CAP: usize = 64 * 1024 * 1024;

pub type Version = (u32, u32, u32);

/// `v1.2.3` or `1.2.3`; anything else is None.
pub fn parse_version(text: &str) -> Option<Version> {
    let text = text.trim();
    let text = text.strip_prefix('v').unwrap_or(text);
    let mut parts = text.split('.');
    let mut next = || -> Option<u32> {
        let p = parts.next()?;
        if p.is_empty() || p.len() > 9 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        p.parse().ok()
    };
    let v = (next()?, next()?, next()?);
    parts.next().is_none().then_some(v)
}

pub fn text(v: Version) -> String {
    format!("{}.{}.{}", v.0, v.1, v.2)
}

/// The version this exe was built as.
pub fn current() -> Version {
    parse_version(env!("CARGO_PKG_VERSION")).expect("package version")
}

/// The setup file of a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub name: String,
    pub url: String,
    /// Lower-case hex SHA-256, when GitHub lists a digest.
    pub sha256: Option<String>,
}

pub fn setup_name(v: Version) -> String {
    format!("Awl-Flow-Setup-{}.exe", text(v))
}

/// The latest release's setup, from the GitHub API's JSON. Ok(None) when
/// the release has no acceptable setup asset.
pub fn parse_release(json: &[u8]) -> Result<Option<Release>, String> {
    let value: serde_json::Value = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    let tag = value["tag_name"].as_str().ok_or("no tag")?;
    let version = parse_version(tag).ok_or("bad tag")?;
    if value["draft"].as_bool() == Some(true) || value["prerelease"].as_bool() == Some(true) {
        return Ok(None);
    }
    let name = setup_name(version);
    let Some(assets) = value["assets"].as_array() else {
        return Ok(None);
    };
    for asset in assets {
        if asset["name"].as_str() != Some(name.as_str()) {
            continue;
        }
        let Some(url) = asset["browser_download_url"].as_str() else {
            continue;
        };
        if !url.starts_with(DOWNLOAD_PREFIX) || !url.ends_with(&format!("/{name}")) {
            continue;
        }
        let sha256 = asset["digest"]
            .as_str()
            .and_then(|d| d.strip_prefix("sha256:"))
            .map(|d| d.to_ascii_lowercase());
        if sha256
            .as_ref()
            .is_some_and(|d| d.len() != 64 || !d.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err("bad digest".into());
        }
        return Ok(Some(Release {
            version,
            name,
            url: url.to_owned(),
            sha256,
        }));
    }
    Ok(None)
}

/// The downloaded file against its digest and size cap.
pub fn verify(bytes: &[u8], release: &Release) -> Result<(), String> {
    if bytes.len() < 1024 || bytes.len() > SETUP_CAP || &bytes[..2] != b"MZ" {
        return Err("not a setup file".into());
    }
    if let Some(expected) = &release.sha256 {
        let got = awl_platform::http::hex(&awl_platform::http::sha256(bytes));
        if &got != expected {
            return Err("digest mismatch".into());
        }
    }
    Ok(())
}

/// The sign-in prompt shows only on an auto start, for a newer version the
/// user did not skip.
pub fn should_prompt(
    autostart: bool,
    current: Version,
    latest: Option<&Release>,
    skipped: Option<Version>,
) -> bool {
    autostart && latest.is_some_and(|r| r.version > current && skipped != Some(r.version))
}

pub fn skip_path(local: &Path) -> PathBuf {
    awl_core::product::data_path(local, "update-skip.txt")
}
pub fn read_skip(path: &Path) -> Option<Version> {
    parse_version(&std::fs::read_to_string(path).ok()?)
}
pub fn write_skip(path: &Path, v: Version) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text(v))
}

/// What the worker reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    UpToDate(Version),
    Downloading(Version),
    /// The setup is running; Awl Flow quits so it can be replaced.
    Installing,
    CheckFailed,
    DownloadFailed,
}
impl Status {
    pub fn message(&self) -> String {
        match self {
            Self::UpToDate(v) => format!("Awl Flow is up to date (v{})", text(*v)),
            Self::Downloading(v) => format!("Downloading Awl Flow {}…", text(*v)),
            Self::Installing => "Installing the update…".into(),
            Self::CheckFailed => "Couldn't check for updates".into(),
            Self::DownloadFailed => "Couldn't download the update".into(),
        }
    }
}

/// The latest release, or None if it has no setup.
pub fn check() -> Result<Option<Release>, String> {
    let json = awl_platform::http::get(LATEST, "application/vnd.github+json", JSON_CAP)?;
    parse_release(&json)
}

/// Download, verify and start the setup with `--update`.
pub fn install(release: &Release) -> Result<(), String> {
    let bytes = awl_platform::http::get(&release.url, "application/octet-stream", SETUP_CAP)?;
    verify(&bytes, release)?;
    let local = std::env::var_os("LOCALAPPDATA").ok_or("no LOCALAPPDATA")?;
    let dir = awl_core::product::data_path(Path::new(&local), "updates");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(&release.name);
    std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    std::process::Command::new(&path)
        .arg("--update")
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// The real updater for the search command: one worker at a time.
pub struct GitHub {
    wake: u32,
    rx: Option<mpsc::Receiver<Status>>,
}
impl GitHub {
    /// `wake`: the overlay thread, woken once per status.
    pub fn new(wake: u32) -> Self {
        Self { wake, rx: None }
    }
}
impl crate::app_search::Updates for GitHub {
    fn start(&mut self) -> bool {
        if self.rx.is_some() {
            return false;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let wake = self.wake;
        std::thread::spawn(move || {
            let send = |s: Status| {
                let _ = tx.send(s);
                awl_platform::wake_thread(wake);
            };
            match check() {
                Err(_) => send(Status::CheckFailed),
                Ok(Some(r)) if r.version > current() => {
                    send(Status::Downloading(r.version));
                    match install(&r) {
                        Ok(()) => send(Status::Installing),
                        Err(_) => send(Status::DownloadFailed),
                    }
                }
                Ok(_) => send(Status::UpToDate(current())),
            }
        });
        true
    }
    fn take(&mut self) -> Vec<Status> {
        let Some(rx) = &self.rx else {
            return Vec::new();
        };
        let mut out = Vec::new();
        loop {
            match rx.try_recv() {
                Ok(s) => out.push(s),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.rx = None;
                    break;
                }
            }
        }
        out
    }
}

/// The sign-in check (AWL_100.md): once, and once more after two minutes
/// if the network was not ready; then the prompt on this worker thread.
/// `quit` is called after the setup has started.
pub fn sign_in_check(quit: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let latest = match check() {
            Ok(r) => r,
            Err(_) => {
                std::thread::sleep(std::time::Duration::from_secs(120));
                match check() {
                    Ok(r) => r,
                    Err(_) => return,
                }
            }
        };
        let Some(local) = std::env::var_os("LOCALAPPDATA") else {
            return;
        };
        let skip = skip_path(Path::new(&local));
        if !should_prompt(true, current(), latest.as_ref(), read_skip(&skip)) {
            return;
        }
        let release = latest.expect("checked by should_prompt");
        let new = text(release.version);
        let answer = awl_platform::dialog::ask(&awl_platform::dialog::Ask {
            title: "Awl Flow",
            heading: &format!("Awl Flow {new} is available"),
            body: &format!(
                "You have {}. Update now? Awl Flow restarts when it's done.",
                text(current())
            ),
            yes: "Update",
            no: "Not now",
            check: Some("Don't show again for this version"),
            checked: false,
        });
        if answer.yes {
            match install(&release) {
                Ok(()) => quit(),
                Err(_) => awl_platform::dialog::tell(
                    "Awl Flow",
                    "Couldn't download the update",
                    "Try again later from search: Update Awl.",
                    true,
                ),
            }
        } else if answer.checked {
            let _ = write_skip(&skip, release.version);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release_json(tag: &str, assets: &str) -> Vec<u8> {
        format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"assets":[{assets}]}}"#)
            .into_bytes()
    }
    fn asset(name: &str, url: &str, digest: Option<&str>) -> String {
        let digest = digest.map_or("null".to_owned(), |d| format!("\"{d}\""));
        format!(r#"{{"name":"{name}","browser_download_url":"{url}","digest":{digest}}}"#)
    }
    const GOOD: &str = "https://github.com/JeremiahOladele/Awl-Flow/releases/download/v1.0.1/Awl-Flow-Setup-1.0.1.exe";

    /// U1: versions.
    #[test]
    fn u1_versions() {
        assert_eq!(parse_version("v1.0.0"), Some((1, 0, 0)));
        assert_eq!(parse_version("1.2.3"), Some((1, 2, 3)));
        for bad in [
            "",
            "v",
            "1.0",
            "1.0.0.0",
            "1.0.x",
            "v1.0.0-beta",
            "-1.0.0",
            "1..0",
            " v1. 0.0",
        ] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
        assert!(parse_version("1.0.10") > parse_version("1.0.9"));
        assert!(parse_version("1.1.0") > parse_version("1.0.99"));
        assert!(parse_version("2.0.0") > parse_version("1.99.99"));
        assert!(!(parse_version("1.0.0") > parse_version("1.0.0")));
        assert_eq!(current(), parse_version(env!("CARGO_PKG_VERSION")).unwrap());
    }

    /// U1: which asset is accepted.
    #[test]
    fn u1_release_assets() {
        let d = "sha256:ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef0123456789";
        let r = parse_release(&release_json(
            "v1.0.1",
            &[
                asset("Awl-Flow-1.0.1.exe", GOOD, None),
                asset("Awl-Flow-Setup-1.0.1.exe", GOOD, Some(d)),
            ]
            .join(","),
        ))
        .unwrap()
        .unwrap();
        assert_eq!(r.version, (1, 0, 1));
        assert_eq!(r.url, GOOD);
        assert_eq!(r.sha256.as_deref(), Some(&d[7..].to_ascii_lowercase()[..]));
        // No digest: accepted, checked by name and host only.
        let r = parse_release(&release_json(
            "1.0.1",
            &asset("Awl-Flow-Setup-1.0.1.exe", GOOD, None),
        ))
        .unwrap()
        .unwrap();
        assert_eq!(r.sha256, None);
        // Rejected assets: wrong name, version, host, repository, scheme.
        for (name, url) in [
            ("Awl-Flow-Setup-1.0.0.exe", GOOD),
            ("awl-flow-setup-1.0.1.exe", GOOD),
            (
                "Awl-Flow-Setup-1.0.1.exe",
                "https://example.com/JeremiahOladele/Awl-Flow/releases/download/v1.0.1/Awl-Flow-Setup-1.0.1.exe",
            ),
            (
                "Awl-Flow-Setup-1.0.1.exe",
                "https://github.com/someone/Awl-Flow/releases/download/v1.0.1/Awl-Flow-Setup-1.0.1.exe",
            ),
            (
                "Awl-Flow-Setup-1.0.1.exe",
                "http://github.com/JeremiahOladele/Awl-Flow/releases/download/v1.0.1/Awl-Flow-Setup-1.0.1.exe",
            ),
            (
                "Awl-Flow-Setup-1.0.1.exe",
                "https://github.com/JeremiahOladele/Awl-Flow/releases/download/v1.0.1/other.exe",
            ),
        ] {
            assert_eq!(
                parse_release(&release_json("v1.0.1", &asset(name, url, None))).unwrap(),
                None,
                "{name} {url}"
            );
        }
        assert_eq!(parse_release(&release_json("v1.0.1", "")).unwrap(), None);
        // Pre-releases and drafts are not offered.
        let pre = String::from_utf8(release_json(
            "v1.0.1",
            &asset("Awl-Flow-Setup-1.0.1.exe", GOOD, None),
        ))
        .unwrap()
        .replace(r#""prerelease":false"#, r#""prerelease":true"#);
        assert_eq!(parse_release(pre.as_bytes()).unwrap(), None);
        // Broken input is an error (shown as "Couldn't check for updates").
        assert!(parse_release(b"not json").is_err());
        assert!(parse_release(&release_json("latest", "")).is_err());
        assert!(
            parse_release(&release_json(
                "v1.0.1",
                &asset("Awl-Flow-Setup-1.0.1.exe", GOOD, Some("sha256:xyz"))
            ))
            .is_err()
        );
    }

    /// U2: the downloaded file must match its digest.
    #[test]
    fn u2_verify() {
        let mut bytes = vec![0u8; 4096];
        bytes[..2].copy_from_slice(b"MZ");
        let digest = awl_platform::http::hex(&awl_platform::http::sha256(&bytes));
        let mut r = Release {
            version: (1, 0, 1),
            name: setup_name((1, 0, 1)),
            url: GOOD.into(),
            sha256: Some(digest),
        };
        assert!(verify(&bytes, &r).is_ok());
        bytes[100] = 1;
        assert_eq!(verify(&bytes, &r), Err("digest mismatch".into()));
        r.sha256 = None;
        assert!(verify(&bytes, &r).is_ok());
        assert!(verify(b"MZ", &r).is_err());
        assert!(verify(&vec![0u8; 4096], &r).is_err());
    }

    /// U3: when the sign-in prompt shows, and the skip file.
    #[test]
    fn u3_prompt_rules() {
        let r = |v| Release {
            version: v,
            name: setup_name(v),
            url: GOOD.into(),
            sha256: None,
        };
        let cur = (1, 0, 0);
        assert!(should_prompt(true, cur, Some(&r((1, 0, 1))), None));
        assert!(!should_prompt(false, cur, Some(&r((1, 0, 1))), None));
        assert!(!should_prompt(true, cur, Some(&r((1, 0, 0))), None));
        assert!(!should_prompt(true, cur, Some(&r((0, 9, 0))), None));
        assert!(!should_prompt(true, cur, None, None));
        assert!(!should_prompt(
            true,
            cur,
            Some(&r((1, 0, 1))),
            Some((1, 0, 1))
        ));
        assert!(should_prompt(
            true,
            cur,
            Some(&r((1, 0, 2))),
            Some((1, 0, 1))
        ));
        let dir = std::env::temp_dir().join(format!("awl-u3-{}", std::process::id()));
        let path = skip_path(&dir);
        assert_eq!(read_skip(&path), None);
        write_skip(&path, (1, 0, 1)).unwrap();
        assert_eq!(read_skip(&path), Some((1, 0, 1)));
        assert!(path.starts_with(dir.join("Awl-Flow")));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            Status::UpToDate((1, 0, 0)).message(),
            "Awl Flow is up to date (v1.0.0)"
        );
    }
}

#[cfg(test)]
mod live_tests {
    /// AWL_100.md U9 (network, read-only; run by hand after a release):
    /// the latest GitHub release is this version, with its setup and digest.
    #[test]
    #[ignore]
    fn u9_live_latest_release_is_this_version() {
        let r = super::check().expect("reachable").expect("setup asset");
        assert_eq!(r.version, super::current());
        assert!(r.sha256.is_some(), "GitHub lists a digest");
    }
}
