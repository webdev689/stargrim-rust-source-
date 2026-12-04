use crate::files::repo_root;
use std::path::Path;
use std::process::Command;

/// One toolchain step: a name for the report, a program and its arguments, and the part of the check it runs in.
#[derive(Debug)]
struct Step {
    name: &'static str,
    program: Program,
    args: &'static [&'static str],
    part: Part,
}

/// The check's parts, each run alone as `cargo xtask check <part>`, so CI can run them side by side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The repo checks, format and lints.
    Rest,
    /// The Rust tests.
    Rust,
}

impl Part {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "rest" => Some(Self::Rest),
            "rust" => Some(Self::Rust),
            _ => None,
        }
    }
}

/// How much of the Rust tests a run takes, and where they are built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Share<'a> {
    /// Every test, built and run here.
    All,
    /// Every test built into this nextest archive and none run, so CI compiles them once for the runners that share
    /// them.
    Archive(&'a str),
    /// That share (`1/2`), built here, or run from the archive another runner built.
    Slice(&'a str, Option<&'a str>),
}

impl<'a> Share<'a> {
    /// The share the words after `check rust` name: none, `archive <file>`, `1/2`, or `1/2 <archive>`.
    pub fn named(words: &[&'a str]) -> Option<Self> {
        match *words {
            [] => Some(Self::All),
            ["archive", file] => Some(Self::Archive(file)),
            [slice] if slice.contains('/') => Some(Self::Slice(slice, None)),
            [slice, file] if slice.contains('/') => Some(Self::Slice(slice, Some(file))),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Program {
    Cargo,
    /// Every Rust test: with cargo-nextest where it is installed, which runs every crate's tests at once, or else
    /// `cargo test`, one crate's after another. The workspace has no doctests, which nextest would not run.
    RustTests,
}

/// The toolchain's own checks, in the order a failure is cheapest to read.
const STEPS: [Step; 3] = [
    Step { name: "format (Rust)", program: Program::Cargo, args: &["fmt", "--all", "--check"], part: Part::Rest },
    Step {
        name: "lints (Rust)",
        program: Program::Cargo,
        args: &["clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"],
        part: Part::Rest,
    },
    Step { name: "tests (Rust)", program: Program::RustTests, args: &[], part: Part::Rust },
];

/// Runs each step and stops at the first that fails, naming it.
pub fn run_all() -> Result<(), String> {
    run_steps(|_| true, Share::All)
}

/// Runs each step of one part of the check, and stops at the first that fails. A share other than all of the Rust
/// tests takes nextest: CI can build them once into an archive and spread running it over runners.
pub fn run_part(part: Part, share: Share) -> Result<(), String> {
    run_steps(|step| step.part == part, share)
}

/// nextest's arguments for the Rust tests: built and run here, archived for other runners, or one share of them run
/// from an archive, whose tests read this checkout's files as they would where it was built.
fn rust_tests(share: Share, root: &Path) -> Vec<String> {
    let root = root.display().to_string();
    let mut args = vec!["nextest", "run"];
    match share {
        Share::Archive(file) => {
            return words(&["nextest", "archive", "--workspace", "--locked", "--archive-file", file]);
        }
        Share::Slice(_, Some(file)) => args.extend(["--archive-file", file, "--workspace-remap", &root]),
        Share::All | Share::Slice(_, None) => args.extend(["--workspace", "--locked"]),
    }
    args.push("--no-fail-fast");
    let partition;
    if let Share::Slice(slice, _) = share {
        partition = format!("slice:{slice}");
        args.extend(["--partition", &partition]);
    }
    words(&args)
}

/// Arguments as the command takes them.
fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|&arg| arg.to_owned()).collect()
}

fn run_steps(chosen: impl Fn(&Step) -> bool, share: Share) -> Result<(), String> {
    let root = repo_root();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let nextest = Command::new(&cargo).args(["nextest", "--version"]).output().is_ok_and(|out| out.status.success());
    if share != Share::All && !nextest {
        println!(
            "== a share of the Rust tests, or their archive, needs cargo-nextest: `cargo install cargo-nextest --locked`"
        );
        return Err("cargo-nextest".to_owned());
    }
    for step in STEPS.iter().filter(|step| chosen(step)) {
        let args = match step.program {
            Program::Cargo => words(step.args),
            Program::RustTests if nextest => rust_tests(share, &root),
            Program::RustTests => words(&["test", "--workspace", "--locked", "--no-fail-fast"]),
        };
        println!("== {}: {cargo} {}", step.name, args.join(" "));
        let passed = Command::new(&cargo).args(&args).current_dir(&root).status().is_ok_and(|status| status.success());
        if !passed {
            println!("== {} failed", step.name);
            return Err(step.name.to_owned());
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "toolchain_tests.rs"]
mod tests;
