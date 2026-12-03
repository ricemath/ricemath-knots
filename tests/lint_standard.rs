//! Lint standard v1 reports skipped JavaScript checks and preserves failures.

#[cfg(test)]
mod common;

use std::process::{Command, Output};

fn javascript_check(setup: &str) -> Output {
    let gate = include_str!("../tools/gate.sh");
    let javascript = gate
        .split("step \"JavaScript lint v1\"\n")
        .nth(1)
        .unwrap()
        .split("step \"Python lint v1\"")
        .next()
        .unwrap();
    Command::new("bash")
        .args(["-c", &format!("set -euo pipefail\n{setup}\n{javascript}")])
        .output()
        .unwrap()
}

#[test]
fn javascript_without_files_reports_the_skip() {
    let output = javascript_check("find() { return 0; }");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: no JavaScript files"));
}

#[test]
fn javascript_without_node_reports_the_skip_and_continues() {
    let output = javascript_check(
        "find() { echo tools/check.mjs; }\n\
         have() { echo \"SKIPPED: $1 is not installed\"; return 1; }",
    );
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: node is not installed"));
}

#[test]
fn javascript_syntax_failure_fails_the_gate() {
    let output = javascript_check(
        "find() { echo tools/check.mjs; }\n\
         have() { return 0; }\nnode() { return 1; }",
    );
    assert!(!output.status.success());
}

#[test]
fn lint_changes_preserve_the_fixture_manifest() {
    assert!(!common::rows().is_empty());
}
