//! `tools/lint/check_fn_docs.py` rejects a public function without its rustdoc sections,
//! accepts the crate, and is a step of the gate with `cargo doc` and `-D warnings`.

use std::path::Path;
use std::process::{Command, Output};

const FULL: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

/// True when python3 is missing; the test then skips and prints the reason.
fn python_missing() -> bool {
    let missing = Command::new("python3").arg("--version").output().is_err();
    if missing {
        eprintln!("SKIPPED: python3 is not installed; this test checks a repository tool");
    }
    missing
}

fn check(root: &Path) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
        .expect("python3 runs")
}

/// Runs the check on a crate of one source file; returns success and the error text.
fn check_source(case: &str, source: &str) -> (bool, String) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    std::fs::create_dir_all(root.join("src/sub")).unwrap();
    std::fs::write(root.join("src/sub/lib.rs"), source).unwrap();
    let out = check(&root);
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn undocumented_function_fails_with_file_line_and_sections() {
    if python_missing() {
        return;
    }
    let (ok, err) = check_source("bare", "/// Text.\n#[must_use]\npub const fn f() {}\n");
    assert!(!ok);
    assert!(
        err.contains("src/sub/lib.rs:3: pub fn f lacks # Usage, # Examples, # See also"),
        "{err}"
    );
}

#[test]
fn result_function_needs_errors_even_with_a_long_signature() {
    if python_missing() {
        return;
    }
    let source = format!("{FULL}pub fn f(\n    a: [u8; 4],\n) -> Result<(), ()>\n{{}}\n");
    let (ok, err) = check_source("result", &source);
    assert!(!ok);
    assert!(err.contains("pub fn f lacks # Errors"), "{err}");
}

#[test]
fn heading_inside_a_code_fence_does_not_count() {
    if python_missing() {
        return;
    }
    let source = "/// # Usage\n/// # Examples\n/// ```\n/// # See also\n/// ```\npub fn f() {}\n";
    let (ok, err) = check_source("fence", source);
    assert!(!ok);
    assert!(err.contains("pub fn f lacks # See also\n"), "{err}");
}

#[test]
fn documented_and_private_functions_pass() {
    if python_missing() {
        return;
    }
    let source = format!(
        "{FULL}pub fn f(g: fn() -> Result<(), ()>) {{}}\n\
         {FULL}/// # Errors\npub fn h() -> Result<(), ()> {{}}\npub(crate) fn i() {{}}\nfn j() {{}}\n"
    );
    let (ok, err) = check_source("full", &source);
    assert!(ok, "{err}");
}

#[test]
fn a_source_tree_without_public_functions_fails() {
    if python_missing() {
        return;
    }
    let (ok, err) = check_source("empty", "fn f() {}\n");
    assert!(!ok);
    assert!(err.contains("no pub fn found"), "{err}");
}

#[test]
fn the_crate_passes() {
    if python_missing() {
        return;
    }
    let out = check(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_gate_runs_the_check_and_cargo_doc_with_warnings_as_errors() {
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("\npython3 -I tools/lint/check_fn_docs.py\n"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc --offline"));
}
