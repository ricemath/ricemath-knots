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
    assert!(gate.contains("differs from the root"));
    assert!(gate.contains("cp -f LICENSE-MIT LICENSE-APACHE NOTICE python/"));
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
