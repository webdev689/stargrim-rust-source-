use super::{Part, STEPS, Share, rust_tests};
use std::path::Path;

fn names(part: Part) -> Vec<&'static str> {
    STEPS.iter().filter(|step| step.part == part).map(|step| step.name).collect()
}

#[test]
fn the_rest_formats_then_lints_and_the_rust_part_runs_the_tests() {
    assert_eq!(names(Part::Rest), ["format (Rust)", "lints (Rust)"]);
    assert_eq!(names(Part::Rust), ["tests (Rust)"]);
}

#[test]
fn a_part_is_named_as_the_command_takes_it() {
    let parts = ["rest", "rust"].map(Part::named);
    assert_eq!(parts, [Some(Part::Rest), Some(Part::Rust)]);
    assert_eq!(Part::named("all"), None);
}

#[test]
fn the_rust_tests_are_named_whole_archived_or_shared_from_an_archive() {
    assert_eq!(Share::named(&[]), Some(Share::All));
    assert_eq!(Share::named(&["archive", "t.tar.zst"]), Some(Share::Archive("t.tar.zst")));
    assert_eq!(Share::named(&["1/2"]), Some(Share::Slice("1/2", None)));
    assert_eq!(Share::named(&["2/2", "t.tar.zst"]), Some(Share::Slice("2/2", Some("t.tar.zst"))));
    for wrong in [&["archive"][..], &["1/2", "a", "b"], &["half", "t.tar.zst"]] {
        assert_eq!(Share::named(wrong), None, "{wrong:?}");
    }
}

#[test]
fn a_share_run_from_an_archive_runs_what_another_runner_built_in_this_checkout() {
    let root = Path::new("/repo");
    let archive = ["nextest", "archive", "--workspace", "--locked", "--archive-file", "a.tar.zst"];
    assert_eq!(rust_tests(Share::Archive("a.tar.zst"), root), archive);
    let from = ["--archive-file", "a.tar.zst", "--workspace-remap", "/repo"];
    let run = [&["nextest", "run"][..], &from, &["--no-fail-fast", "--partition", "slice:1/2"]].concat();
    assert_eq!(rust_tests(Share::Slice("1/2", Some("a.tar.zst")), root), run);
    let here = ["nextest", "run", "--workspace", "--locked", "--no-fail-fast", "--partition", "slice:2/2"];
    assert_eq!(rust_tests(Share::Slice("2/2", None), root), here);
    assert_eq!(rust_tests(Share::All, root), ["nextest", "run", "--workspace", "--locked", "--no-fail-fast"]);
}
