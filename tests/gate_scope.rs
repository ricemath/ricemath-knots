//! The review gate scope: `tools/gate_scope.py --self-test` must pass.
//! Repository runs require python3 and the tool; packaged runs can omit them.

#[cfg(test)]
mod common;
#[cfg(test)]
mod tool_present;

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = root.join("tools/gate_scope.py");
    if !tool.exists() {
        // A packaged crate has neither the tool nor tools/gate.sh; only a repository run needs it.
        if root.join("tools/gate.sh").exists() {
            assert_ne!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                Ok("1"),
                "MISSING TOOL: tools/gate_scope.py"
            );
        }
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("run gate_scope self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
