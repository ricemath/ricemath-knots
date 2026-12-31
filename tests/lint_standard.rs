//! Lint standard v1 requires JavaScript tools and preserves file guards and failures.

#[cfg(test)]
mod common;
#[cfg(test)]
mod tool_present;

#[cfg(unix)]
use tool_present::tool_present;

#[cfg(unix)]
use std::process::{Command, Output};

#[cfg(unix)]
fn javascript_check(setup: &str) -> Output {
    let gate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"),
    )
    .unwrap();
    let javascript = gate
        .split("step \"JavaScript lint v1\"\n")
        .nth(1)
        .unwrap()
        .split("step \"Python lint v1\"")
        .next()
        .unwrap();
    let prerequisites = gate
        .split("fail()")
        .nth(1)
        .unwrap()
        .split("# Check every prerequisite")
        .next()
        .unwrap();
    Command::new("bash")
        .args([
            "-c",
            &format!("set -euo pipefail\nfail(){prerequisites}\n{setup}\n{javascript}"),
        ])
        .output()
        .unwrap()
}

#[test]
#[cfg(unix)]
fn javascript_without_files_reports_the_skip() {
    if !tool_present("bash", "--version") {
        return;
    }
    let output = javascript_check("find() { return 0; }");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("no JavaScript files"));
}

#[test]
#[cfg(unix)]
fn javascript_without_node_fails_the_prerequisite() {
    if !tool_present("bash", "--version") {
        return;
    }
    let output = javascript_check("command() { return 1; }\nrequire_tool node");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("MISSING TOOL: node")
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("SKIPPED"));
}

#[test]
#[cfg(unix)]
fn javascript_syntax_failure_fails_the_gate() {
    if !tool_present("bash", "--version") {
        return;
    }
    let output = javascript_check(
        "find() { echo tools/check.mjs; }\n\
         have() { return 0; }\nnode() { return 1; }",
    );
    assert!(!output.status.success());
}
