//! The exact input numbers through the public types, and the tool that writes the `_f32` and `_ratio` forms.

#[cfg(test)]
mod common;
#[path = "tool_present/mod.rs"]
mod tool_present;

use ricemath_knots::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        eprintln!("SKIP: packaged crate omits tools/");
        return;
    }
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn c_generator_checks_the_number_form_index() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(here)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("C number forms: 31 functions checked")
    );
}

#[test]
fn c_coverage_rejects_a_missing_form_and_an_undocumented_exclusion() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        return;
    }
    let script = r#"
import importlib.util
spec = importlib.util.spec_from_file_location("capi", "tools/gen_capi.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
row = dict(function="example", f32="-", ratio="-", integer="-", reason="no real number")
names = {"rm_knots_example"}
assert not module.form_problems(row, names)
for column, ending in (("f32", "_f32"), ("ratio", "_ratio"), ("integer", "_i64")):
    changed = dict(row, **{column: "rounded"})
    assert module.form_problems(changed, names) == ["rm_knots_example" + ending + ": missing C number form"]
    assert not module.form_problems(changed, names | {"rm_knots_example" + ending})
    assert module.form_problems(row, names | {"rm_knots_example" + ending}) == ["rm_knots_example" + ending + ": excluded by the number-form index"]
assert len(module.form_problems(dict(row, reason=""), names)) == 3
assert module.form_problems(row, set()) == ["rm_knots_example: no C binding for the indexed function"]
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(here)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
