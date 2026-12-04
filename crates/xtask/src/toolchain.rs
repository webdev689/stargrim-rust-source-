use crate::files::repo_root;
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
    run_steps(|_| true)
}

/// Runs each step of one part of the check, and stops at the first that fails.
pub fn run_part(part: Part) -> Result<(), String> {
    run_steps(|step| step.part == part)
}

/// The command that runs the Rust tests: nextest's where it is installed, else cargo's.
fn rust_tests(nextest: bool) -> Vec<String> {
    let runner: &[&str] = if nextest { &["nextest", "run"] } else { &["test"] };
    [runner, &["--workspace", "--locked", "--no-fail-fast"]].concat().into_iter().map(str::to_owned).collect()
}

fn run_steps(chosen: impl Fn(&Step) -> bool) -> Result<(), String> {
    let root = repo_root();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let nextest = Command::new(&cargo).args(["nextest", "--version"]).output().is_ok_and(|out| out.status.success());
    for step in STEPS.iter().filter(|step| chosen(step)) {
        let args = match step.program {
            Program::Cargo => step.args.iter().map(|&arg| arg.to_owned()).collect(),
            Program::RustTests => rust_tests(nextest),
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
