//! Checks that NOTICE carries the licence texts of the compiled crates, and that the wheel, the npm
//! package and the C archive are each built with the same NOTICE as the repository root.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

const MARK: &str = "==== Licence texts of the code that compiled packages contain ====";

#[test]
fn notice_has_the_licence_section_with_the_standard_library_entry() {
    let notice = read("NOTICE");
    assert!(
        notice.contains(MARK),
        "NOTICE lacks the licence-text section"
    );
    assert!(notice.contains("Rust standard library"));
}

#[test]
fn notice_licence_section_is_after_the_first_part() {
    let notice = read("NOTICE");
    let head = notice.split(MARK).next().unwrap_or_default();
    assert!(
        head.starts_with("ricemath-knots"),
        "first part of NOTICE changed its start"
    );
    assert!(head.len() > 100, "first part of NOTICE is missing");
}

#[test]
fn gate_runs_the_notice_check_and_compares_the_wheel() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("python3 -I tools/third_party_notices.py --check"));
    let checker = read("tools/python/check_wheel_licences.py");
    assert!(checker.contains("has different"));
    assert!(gate.contains("bash tools/python/stage_licences.sh"));
    assert!(gate.contains("python3 -I tools/python/check_wheel_licences.py target/wheels"));
}

/// Returns one problem per `maturin build` step that does not stage the licence files before the
/// build, or does not check its wheels after the build. Steps are split at the `      - ` marker of
/// the workflow (six spaces, then a dash), so a matrix entry is not taken for a step.
fn wheel_step_problems(workflow: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for step in workflow
        .split("\n      - ")
        .filter(|s| s.contains("maturin build"))
    {
        let build = step.find("maturin build").unwrap_or_default();
        let stage = step.find("tools/python/stage_licences.sh");
        let check = step.find("tools/python/check_wheel_licences.py");
        match (stage, check) {
            (Some(s), Some(c)) if s < build && c > build => {}
            _ => problems.push(step.lines().next().unwrap_or_default().to_string()),
        }
    }
    problems
}

#[test]
fn every_maturin_build_step_stages_and_checks_the_licences() {
    let workflow = read(".github/workflows/wheels.yml");
    let problems = wheel_step_problems(&workflow);
    assert!(
        problems.is_empty(),
        "wheel steps without the licence stage or check: {problems:?}"
    );
    assert!(workflow.matches("maturin build").count() >= 3);
}

#[test]
fn a_changed_copy_of_the_wheel_steps_is_refused() {
    let workflow = read(".github/workflows/wheels.yml");
    let no_stage = workflow.replace("bash tools/python/stage_licences.sh\n", "");
    assert!(
        !wheel_step_problems(&no_stage).is_empty(),
        "missing stage was accepted"
    );
    let no_check = workflow.replace(
        "python tools/python/check_wheel_licences.py wheelhouse\n",
        "",
    );
    assert!(
        !wheel_step_problems(&no_check).is_empty(),
        "missing check was accepted"
    );
    let stage_line = "          bash tools/python/stage_licences.sh\n";
    let moved = workflow.replacen(stage_line, "", 1).replacen(
        "python -m maturin build --release --locked --out ../wheelhouse",
        "python -m maturin build --release --locked --out ../wheelhouse\n          bash tools/python/stage_licences.sh",
        1,
    );
    assert!(
        !wheel_step_problems(&moved).is_empty(),
        "stage after the build was accepted"
    );
}

#[test]
fn wheel_source_copies_are_git_ignored() {
    let ignore = read(".gitignore");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(
            ignore.contains(&format!("/python/{name}")),
            "{name} copy is not ignored"
        );
    }
}

#[test]
fn npm_package_and_c_archive_ship_the_notice() {
    let build = read("wasm/build-npm.sh");
    assert!(
        build.contains("NOTICE"),
        "wasm/build-npm.sh does not copy NOTICE"
    );
    let package = read("wasm/js/package.json");
    assert!(
        package.contains("\"NOTICE\""),
        "npm package does not list NOTICE"
    );
    let release = read(".github/workflows/c-release.yml");
    assert!(
        release.contains("NOTICE"),
        "C archive step does not copy NOTICE"
    );
}
