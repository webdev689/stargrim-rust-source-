use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use super::*;

/// A release's JSON as GitHub gives it, trimmed to what the launcher reads.
fn release_json(tag: &str, url: &str, digest: &str) -> String {
    serde_json::json!({
        "tag_name": tag,
        "assets": [
            { "name": "Stargrim.exe", "browser_download_url": "https://example.com/Stargrim.exe" },
            { "name": archive_name(std::env::consts::OS), "browser_download_url": url, "digest": digest },
        ],
    })
    .to_string()
}

/// A fresh folder of the test's own.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stargrim-launcher-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A build's archive holding a stand-in game that says `says`.
fn archive(name: &str, says: &str) -> Vec<u8> {
    let source = folder(&format!("{name}-source"));
    fs::write(source.join(format!("{GAME}{}", std::env::consts::EXE_SUFFIX)), says).unwrap();
    let packed = source.with_extension("tar.gz");
    assert!(Command::new("tar").arg("-czf").arg(&packed).arg("-C").arg(&source).arg(".").status().unwrap().success());
    fs::read(packed).unwrap()
}

fn sha256_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Serves GitHub's two answers on this machine, `rounds` times: the release at /latest and its archive at /archive.
fn github(tag: &'static str, bytes: Vec<u8>, digest: String, rounds: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let json = release_json(tag, &format!("{base}/archive"), &format!("sha256:{digest}"));
    std::thread::spawn(move || {
        for stream in listener.incoming().take(rounds) {
            let mut stream = stream.unwrap();
            let mut request = String::new();
            BufReader::new(&stream).read_line(&mut request).unwrap();
            let body = if request.contains("/latest") { json.as_bytes() } else { &bytes[..] };
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(body).unwrap();
        }
    });
    format!("{base}/latest")
}

#[test]
fn a_release_gives_this_systems_archive_and_its_digest() {
    let json = release_json("build-1a2b3c4", "https://example.com/a.tar.gz", "sha256:00ff");
    let release = release_of(&json, std::env::consts::OS).unwrap();
    assert_eq!(release.tag, "build-1a2b3c4");
    assert_eq!(release.url, "https://example.com/a.tar.gz");
    assert_eq!(release.sha256.as_deref(), Some("00ff"));
    assert!(release_of(&json, "plan9").unwrap_err().contains("no stargrim-plan9.tar.gz"));
}

#[test]
fn a_tag_that_is_not_a_plain_name_is_refused() {
    for tag in ["../escape", "a/b", "a\\b", "", ".."] {
        let json = release_json(tag, "https://example.com/a.tar.gz", "sha256:00");
        assert!(release_of(&json, std::env::consts::OS).is_err(), "{tag:?}");
    }
}

#[test]
fn an_update_installs_the_new_build_keeps_it_while_newest_and_replaces_the_old() {
    let home = folder("update");
    let old = home.join("builds").join("build-old");
    fs::create_dir_all(&old).unwrap();
    fs::write(home.join("current"), "build-old").unwrap();
    let bytes = archive("update", "new game");
    let latest = github("build-new", bytes.clone(), sha256_of(&bytes), 3);
    assert_eq!(update(&latest, &home), Ok(Updated::To("build-new".to_owned())));
    let game = current(&home).unwrap();
    assert_eq!(fs::read_to_string(&game).unwrap(), "new game");
    assert!(game.starts_with(home.join("builds").join("build-new")));
    assert!(!old.exists(), "the old build is gone");
    assert_eq!(update(&latest, &home), Ok(Updated::AlreadyNewest("build-new".to_owned())));
}

#[test]
fn a_damaged_download_is_refused_and_the_build_here_stays() {
    let home = folder("damaged");
    let bytes = archive("damaged", "new game");
    let latest = github("build-new", bytes, sha256_of(b"something else"), 2);
    assert!(update(&latest, &home).unwrap_err().contains("damaged"));
    assert_eq!(current(&home), None, "nothing installed");
}
