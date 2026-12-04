//! The Stargrim launcher, the program the player installs: each time it opens it brings the game up to the newest
//! build among the repository's GitHub releases, then starts it. Without GitHub it plays the build already here.
#![allow(clippy::print_stdout, reason = "the launcher reports to its console window")]

use std::path::PathBuf;
use std::process::{Command, ExitCode};

use launcher::Updated;

/// The newest of the repository's releases, as GitHub's API gives it.
const LATEST: &str = "https://api.github.com/repos/webdev689/stargrim-rust-source-/releases/latest";

/// Where the builds live: the player's own programs folder on Windows, elsewhere beside the launcher.
fn home() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(|local| PathBuf::from(local).join("Stargrim"))
        .or_else(|| Some(std::env::current_exe().ok()?.parent()?.join("stargrim-builds")))
        .unwrap_or_else(|| PathBuf::from("stargrim-builds"))
}

fn main() -> ExitCode {
    let home = home();
    println!("looking for a newer build of Stargrim");
    match launcher::update(LATEST, &home) {
        Ok(Updated::To(tag)) => println!("updated to {tag}"),
        Ok(Updated::AlreadyNewest(tag)) => println!("{tag} is the newest build"),
        Err(reason) => println!("{reason}; playing the build already here"),
    }
    let Some(game) = launcher::current(&home) else {
        println!("no build is installed yet: open the launcher again once this computer is online");
        wait();
        return ExitCode::FAILURE;
    };
    let folder = game.parent().map(PathBuf::from).unwrap_or_default();
    match Command::new(&game).current_dir(folder).spawn() {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            println!("could not start {}: {error}", game.display());
            wait();
            ExitCode::FAILURE
        }
    }
}

/// Keeps the window open until the player has read what went wrong.
fn wait() {
    println!("press Enter to close");
    let _ = std::io::stdin().read_line(&mut String::new());
}
