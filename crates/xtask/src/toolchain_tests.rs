use super::{Part, STEPS, rust_tests};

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
fn the_rust_tests_run_with_nextest_where_it_is_installed_and_cargo_test_where_not() {
    assert_eq!(rust_tests(true), ["nextest", "run", "--workspace", "--locked", "--no-fail-fast"]);
    assert_eq!(rust_tests(false), ["test", "--workspace", "--locked", "--no-fail-fast"]);
}
