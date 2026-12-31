//! `tools/lint/check_fn_docs.py` rejects a public function without its rustdoc sections,
//! accepts the crate, and is a step of the gate with `cargo doc` and `-D warnings`.

#[cfg(test)]
mod common;
#[cfg(test)]
mod tool_present;

#[cfg(unix)]
use tool_present::tool_present;

#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::process::{Command, Output};

#[cfg(unix)]
const FULL: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

#[cfg(unix)]
fn check(root: &Path) -> Option<Output> {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        eprintln!("SKIP: tools/ is not included in this package");
        return None;
    }
    if !tool_present("python3", "--version") {
        return None;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    match Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
    {
        Ok(output) => Some(output),
        Err(error) => {
            eprintln!("SKIP: cannot start python3: {error}");
            None
        }
    }
}

#[cfg(unix)]
/// Runs the check on a crate of one source file; returns success and the error text.
#[cfg(unix)]
fn check_source(case: &str, source: &str) -> Option<(bool, String)> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    std::fs::create_dir_all(root.join("src/sub")).unwrap();
    std::fs::write(root.join("src/sub/lib.rs"), source).unwrap();
    let out = check(&root)?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
#[cfg(unix)]
fn undocumented_function_fails_with_file_line_and_sections() {
    let Some((ok, err)) = check_source("bare", "/// Text.\n#[must_use]\npub const fn f() {}\n")
    else {
        return;
    };
    assert!(!ok);
    assert!(
        err.contains("src/sub/lib.rs:3: pub fn f lacks # Usage, # Examples, # See also"),
        "{err}"
    );
}

#[test]
#[cfg(unix)]
fn result_function_needs_errors_even_with_a_long_signature() {
    let source = format!("{FULL}pub fn f(\n    a: [u8; 4],\n) -> Result<(), ()>\n{{}}\n");
    let Some((ok, err)) = check_source("result", &source) else {
        return;
    };
    assert!(!ok);
    assert!(err.contains("pub fn f lacks # Errors"), "{err}");
}

#[test]
#[cfg(unix)]
fn heading_inside_a_code_fence_does_not_count() {
    let source = "/// # Usage\n/// # Examples\n/// ```\n/// # See also\n/// ```\npub fn f() {}\n";
    let Some((ok, err)) = check_source("fence", source) else {
        return;
    };
    assert!(!ok);
    assert!(err.contains("pub fn f lacks # See also\n"), "{err}");
}

#[test]
#[cfg(unix)]
fn documented_and_private_functions_pass() {
    let source = format!(
        "{FULL}pub fn f(g: fn() -> Result<(), ()>) {{}}\n\
         {FULL}/// # Errors\npub fn h() -> Result<(), ()> {{}}\npub(crate) fn i() {{}}\nfn j() {{}}\n"
    );
    let Some((ok, err)) = check_source("full", &source) else {
        return;
    };
    assert!(ok, "{err}");
}

#[test]
#[cfg(unix)]
fn a_source_tree_without_public_functions_fails() {
    let Some((ok, err)) = check_source("empty", "fn f() {}\n") else {
        return;
    };
    assert!(!ok);
    assert!(err.contains("no pub fn found"), "{err}");
}

#[test]
#[cfg(unix)]
fn the_crate_passes() {
    let Some(out) = check(Path::new(env!("CARGO_MANIFEST_DIR"))) else {
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
#[cfg(unix)]
fn generated_forms_use_plain_function_documentation() {
    // Given generated forms, when docs are checked, then only the handwritten function needs sections.
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("generated-forms-docs");
    std::fs::create_dir_all(root.join("src/generated")).unwrap();
    std::fs::write(
        root.join("src/plain.rs"),
        format!("{FULL}pub fn plain() {{}}\n"),
    )
    .unwrap();
    std::fs::write(
        root.join("src/generated/plain.rs"),
        "pub fn plain_f32() {}\npub fn plain_ratio() {}\n",
    )
    .unwrap();
    let Some(out) = check(&root) else {
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
#[cfg(unix)]
fn handwritten_forms_still_need_documentation() {
    // Given handwritten forms, when sections are absent, then the check rejects both suffixes.
    let Some((ok, err)) = check_source(
        "handwritten-forms-docs",
        "pub fn plain_f32() {}\npub fn plain_ratio() {}\n",
    ) else {
        return;
    };
    assert!(!ok);
    assert!(err.contains("pub fn plain_f32 lacks # Usage"), "{err}");
    assert!(err.contains("pub fn plain_ratio lacks # Usage"), "{err}");
}

#[test]
fn the_gate_runs_the_check_and_cargo_doc_with_warnings_as_errors() {
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("\npython3 -I tools/lint/check_fn_docs.py\n"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc --offline"));
}
