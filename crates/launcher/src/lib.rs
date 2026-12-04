//! The launcher's work: find the newest build among the repository's GitHub releases, install it beside the builds
//! already here when it is new, and name the game to start. Each build sits in a folder of its own under `builds`,
//! and the file `current` names the one to play, so a game still running from an older build is never overwritten.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use sha2::{Digest, Sha256};

/// The game's program inside a build.
pub const GAME: &str = "stargrim";

/// A release as the launcher reads it: its tag, and this system's archive with its digest when GitHub gives one.
#[derive(Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub url: String,
    pub sha256: Option<String>,
}

/// What an update did.
#[derive(Debug, PartialEq, Eq)]
pub enum Updated {
    AlreadyNewest(String),
    To(String),
}

/// The archive a release carries for `os` (`std::env::consts::OS`).
pub fn archive_name(os: &str) -> String {
    format!("{GAME}-{os}.tar.gz")
}

/// The release in GitHub's JSON for a release, with `os`'s archive. A tag becomes a folder's name, so it may hold
/// only letters, digits, dots, dashes and underscores.
pub fn release_of(json: &str, os: &str) -> Result<Release, String> {
    let release: serde_json::Value = serde_json::from_str(json).map_err(|error| format!("the release: {error}"))?;
    let tag = release["tag_name"].as_str().ok_or("the release has no tag")?;
    let plain = |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_');
    if tag.is_empty() || !tag.chars().all(plain) || tag.starts_with('.') {
        return Err(format!("the release's tag {tag:?} is not a plain name"));
    }
    let name = archive_name(os);
    let assets = release["assets"].as_array().ok_or("the release lists no files")?;
    let asset =
        assets.iter().find(|asset| asset["name"] == name.as_str()).ok_or(format!("the release has no {name}"))?;
    let url = asset["browser_download_url"].as_str().ok_or(format!("{name} has no address"))?;
    let sha256 = asset["digest"].as_str().and_then(|digest| digest.strip_prefix("sha256:")).map(str::to_owned);
    Ok(Release { tag: tag.to_owned(), url: url.to_owned(), sha256 })
}

/// The game of the build `home` plays now, if one is installed.
pub fn current(home: &Path) -> Option<PathBuf> {
    let tag = fs::read_to_string(home.join("current")).ok()?;
    let game = home.join("builds").join(tag.trim()).join(format!("{GAME}{}", std::env::consts::EXE_SUFFIX));
    game.is_file().then_some(game)
}

/// Brings `home` up to the release at `latest` (GitHub's address of the newest release): downloads its archive for
/// this system, checks it against GitHub's digest, unpacks it into a folder of its own and makes it the current
/// build, then removes the older builds no game is running from.
pub fn update(latest: &str, home: &Path) -> Result<Updated, String> {
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(900))).build().into();
    let json = agent
        .get(latest)
        .header("User-Agent", "stargrim-launcher")
        .header("Accept", "application/vnd.github+json")
        .call()
        .and_then(|mut answer| answer.body_mut().read_to_string())
        .map_err(|error| format!("could not ask GitHub for the newest build: {error}"))?;
    let release = release_of(&json, std::env::consts::OS)?;
    let installed = fs::read_to_string(home.join("current")).unwrap_or_default();
    if installed.trim() == release.tag && current(home).is_some() {
        return Ok(Updated::AlreadyNewest(release.tag));
    }
    let builds = home.join("builds");
    fs::create_dir_all(&builds).map_err(|error| format!("could not make {}: {error}", builds.display()))?;
    let archive = home.join("download.tar.gz");
    let mut bytes = Vec::new();
    agent
        .get(&release.url)
        .header("User-Agent", "stargrim-launcher")
        .call()
        .map_err(|error| format!("could not download {}: {error}", release.tag))?
        .body_mut()
        .as_reader()
        .read_to_end(&mut bytes)
        .map_err(|error| format!("the download of {} broke off: {error}", release.tag))?;
    if let Some(expected) = &release.sha256 {
        let got: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        if &got != expected {
            return Err(format!("{} arrived damaged: its digest is not GitHub's", release.tag));
        }
    }
    fs::write(&archive, &bytes).map_err(|error| format!("could not keep the download: {error}"))?;
    install(&archive, &builds, &release.tag)?;
    let _ = fs::remove_file(&archive);
    let pointer = home.join("current.part");
    fs::write(&pointer, &release.tag)
        .and_then(|()| fs::rename(&pointer, home.join("current")))
        .map_err(|error| format!("could not make {} the current build: {error}", release.tag))?;
    prune(&builds, &release.tag);
    Ok(Updated::To(release.tag))
}

/// Unpacks `archive` into `builds/<tag>`, by way of a folder that becomes the build's only once it is whole. Windows
/// has carried `tar` since 2018.
fn install(archive: &Path, builds: &Path, tag: &str) -> Result<(), String> {
    let part = builds.join(format!("{tag}.part"));
    let _ = fs::remove_dir_all(&part);
    fs::create_dir_all(&part).map_err(|error| format!("could not make {}: {error}", part.display()))?;
    let unpacked = Command::new(tar())
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(&part)
        .status()
        .map_err(|error| format!("could not run tar: {error}"))?;
    if !unpacked.success() {
        return Err(format!("tar could not unpack {tag}"));
    }
    let done = builds.join(tag);
    let _ = fs::remove_dir_all(&done);
    fs::rename(&part, &done).map_err(|error| format!("could not finish installing {tag}: {error}"))
}

/// Windows' own `tar`, by its full path: Windows looks for a bare `tar` in the launcher's folder first, so one lying
/// beside it (in Downloads, say) would run in its place.
fn tar() -> PathBuf {
    match std::env::var_os("SystemRoot") {
        Some(root) if cfg!(windows) => Path::new(&root).join("System32").join("tar.exe"),
        _ => PathBuf::from("tar"),
    }
}

/// Removes every build but `keep`; one a game is still running from stays until the next update.
fn prune(builds: &Path, keep: &str) {
    let Ok(entries) = fs::read_dir(builds) else { return };
    for entry in entries.flatten() {
        if entry.file_name() != keep {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
