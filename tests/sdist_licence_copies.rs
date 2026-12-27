//! Checks that the source package is built by `tools/python/build_sdist.sh` with the licence copies in
//! python/ moved out for the build and put back afterwards, and that no workflow job runs
//! `maturin sdist` directly.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn build_sdist_with_licence_copies_in_python_keeps_one_copy_at_root_and_restores_them() {
    let root = root();
    let python = root.join("python");
    let mut created = Vec::new();
    for name in LICENCES {
        let copy = python.join(name);
        if !copy.exists() {
            fs::copy(root.join(name), &copy).expect("copy licence file into python/");
            created.push(copy);
        }
    }
    let before: Vec<Vec<u8>> = LICENCES
        .iter()
        .map(|n| fs::read(python.join(n)).expect("copy present before the build"))
        .collect();

    let out = std::env::temp_dir().join(format!("sdist-licence-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    let status = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .current_dir(&root)
        .status()
        .expect("run build_sdist.sh");
    assert!(status.success(), "build_sdist.sh exits {status}");

    for (name, bytes) in LICENCES.iter().zip(&before) {
        let restored = fs::read(python.join(name)).expect("copy back in python/ after the build");
        assert_eq!(&restored, bytes, "{name} in python/ is restored unchanged");
    }

    let archive = fs::read_dir(&out)
        .expect("output folder")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("pyrmathknots-") && n.ends_with(".tar.gz"))
        })
        .expect("one pyrmathknots-*.tar.gz in the output folder");
    let listing = Command::new("tar")
        .arg("-tzf")
        .arg(&archive)
        .output()
        .expect("list the archive");
    assert!(listing.status.success(), "tar lists the archive");
    let names = String::from_utf8_lossy(&listing.stdout);
    for name in LICENCES {
        let at_root = names
            .lines()
            .filter(|l| l.split_once('/').is_some_and(|(_, rest)| rest == name))
            .count();
        assert_eq!(at_root, 1, "{name} appears once at the root of the archive");
    }

    let _ = fs::remove_dir_all(&out);
    for copy in created {
        let _ = fs::remove_file(copy);
    }
}

fn workflow_files() -> Vec<PathBuf> {
    let dir = root().join(".github/workflows");
    fs::read_dir(&dir)
        .expect("workflow folder")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yml" || x == "yaml"))
        .collect()
}

#[test]
fn no_workflow_job_runs_maturin_sdist_directly() {
    let mut offenders = Vec::new();
    for path in workflow_files() {
        let text = fs::read_to_string(&path).expect("read workflow");
        for (i, line) in text.lines().enumerate() {
            if line.contains("maturin") && line.contains("sdist") {
                offenders.push(format!("{}:{}", display(&path), i + 1));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "maturin sdist run directly: {offenders:?}"
    );
}

fn display(path: &Path) -> String {
    path.strip_prefix(root())
        .unwrap_or(path)
        .display()
        .to_string()
}
