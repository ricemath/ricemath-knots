//! Checks the C release workflow file and the prebuilt archives section of the C API document.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    fs::read_to_string(&path).unwrap_or_default()
}

/// Returns the problems found in a workflow text. An empty list means the text is good.
fn problems(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for needle in [
        "tags: ['v*', 'c-v*']",
        "workflow_dispatch:",
        "SHA256SUMS.txt",
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(needle) {
            bad.push(format!("missing {needle}"));
        }
    }
    for line in text.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit('@').next().unwrap_or("");
            if !spec.contains('@') || sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit())
            {
                bad.push(format!("unpinned action: {line}"));
            }
        }
    }
    let release = text.split("\n  release:\n").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") {
        bad.push("release job is not gated on push".to_string());
    }
    bad
}

#[test]
fn workflow_passes_the_checks() {
    let text = read(".github/workflows/c-release.yml");
    assert_eq!(problems(&text), Vec::<String>::new());
}

#[test]
fn removing_the_push_gate_fails() {
    let text =
        read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(problems(&text).iter().any(|p| p.contains("gated on push")));
}

#[test]
fn removing_an_action_pin_fails() {
    let text = read(".github/workflows/c-release.yml")
        .replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7");
    assert!(problems(&text).iter().any(|p| p.contains("unpinned")));
}

#[test]
fn document_has_the_archives_section() {
    let doc = read("docs/c-api.md");
    assert!(doc.contains("## Prebuilt archives"));
    assert!(doc.contains("https://github.com/ricemath/ricemath-knots/releases"));
    assert!(doc.contains("ricemath-knots-capi-<version>-<target>"));
    assert!(doc.contains("sha256sum -c SHA256SUMS.txt"));
}

#[test]
fn matrix_has_ten_entries_and_level_flags() {
    let text = read(".github/workflows/c-release.yml");
    let build = text.split("\n  release:\n").next().unwrap_or("");
    assert_eq!(build.matches("            level: ").count(), 10);
    assert_eq!(build.matches("level: baseline").count(), 6);
    assert_eq!(build.matches("level: x86-64-v3").count(), 2);
    assert_eq!(build.matches("level: x86-64-v4").count(), 2);
    assert!(build.contains("target: aarch64-pc-windows-msvc"));
    assert!(build.contains("os: windows-11-arm"));
    assert!(build.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(build.contains("RICEMATH_KNOTS_LIB="));
    assert!(build.contains("built and not run"));
    assert!(text.contains("-eq 10"));
    assert!(!text.contains("-eq 5\n"));
}

#[test]
fn document_has_the_archive_table() {
    let doc = read("docs/c-api.md");
    let normal = doc.find("(normal, recommended)").unwrap_or(usize::MAX);
    let v3 = doc.find("-x86-64-v3`").unwrap_or(0);
    assert!(normal < v3);
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(doc.contains("aarch64-pc-windows-msvc"));
}
