//! Linux: the built shared library has the SONAME lib<name>.so, and a program linked
//! with its full path records only the short name as NEEDED.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

fn shared_library() -> Option<PathBuf> {
    // cargo test does not build the cdylib, so use the one that `cargo build -p ricemath-knots-capi` made.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root.join("target"), PathBuf::from);
    ["release", "debug"]
        .iter()
        .map(|profile| target.join(profile).join("libricemath_knots_capi.so"))
        .find(|lib| lib.exists())
}

#[test]
fn shared_library_has_soname() {
    let lib = shared_library()
        .expect("no libricemath_knots_capi.so; run cargo build -p ricemath-knots-capi first");
    let out = Command::new("readelf")
        .arg("-d")
        .arg(&lib)
        .output()
        .expect("run readelf");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("Library soname: [libricemath_knots_capi.so]"),
        "unexpected dynamic section:\n{text}"
    );
}

#[test]
fn program_needs_only_short_name() {
    let lib = shared_library()
        .expect("no libricemath_knots_capi.so; run cargo build -p ricemath-knots-capi first");
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let bin = dir.join("prog");
    let status = Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg(format!("-Wl,-rpath,{}", lib.parent().unwrap().display()))
        .arg("-o")
        .arg(&bin)
        .status()
        .expect("run cc");
    assert!(status.success(), "link failed");
    let out = Command::new("readelf")
        .arg("-d")
        .arg(&bin)
        .output()
        .expect("run readelf");
    let text = String::from_utf8_lossy(&out.stdout);
    let needed: Vec<&str> = text.lines().filter(|l| l.contains("(NEEDED)")).collect();
    assert!(
        needed
            .iter()
            .any(|l| l.contains("[libricemath_knots_capi.so]")),
        "NEEDED has no short name:\n{text}"
    );
    assert!(
        !needed.iter().any(|l| l.contains('/')),
        "NEEDED holds a path:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
