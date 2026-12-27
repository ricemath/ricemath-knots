//! Linux: the built shared library has the SONAME lib<name>.so, and a program linked
//! with its full path records only the short name as NEEDED.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

fn shared_library() -> PathBuf {
    // target/<profile>/deps/<test-binary> -> target/<profile>/
    let exe = std::env::current_exe().expect("test binary path");
    let profile_dir = exe.parent().and_then(|p| p.parent()).expect("profile dir");
    profile_dir.join("libricemath_knots_capi.so")
}

#[test]
fn shared_library_has_soname() {
    let lib = shared_library();
    assert!(lib.exists(), "missing {}", lib.display());
    let out = Command::new("readelf").arg("-d").arg(&lib).output().expect("run readelf");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("Library soname: [libricemath_knots_capi.so]"),
        "unexpected dynamic section:\n{text}"
    );
}

#[test]
fn program_needs_only_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let bin = dir.join("prog");
    let status = Command::new("cc")
        .arg(&src)
        .arg(&lib)
        .arg("-Wl,--no-as-needed")
        .arg(format!("-Wl,-rpath,{}", lib.parent().unwrap().display()))
        .arg("-o")
        .arg(&bin)
        .status()
        .expect("run cc");
    assert!(status.success(), "link failed");
    let out = Command::new("readelf").arg("-d").arg(&bin).output().expect("run readelf");
    let text = String::from_utf8_lossy(&out.stdout);
    let needed: Vec<&str> = text.lines().filter(|l| l.contains("(NEEDED)")).collect();
    assert!(
        needed.iter().any(|l| l.contains("[libricemath_knots_capi.so]")),
        "NEEDED has no short name:\n{text}"
    );
    assert!(
        !needed.iter().any(|l| l.contains('/')),
        "NEEDED holds a path:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
