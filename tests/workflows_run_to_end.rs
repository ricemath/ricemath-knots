//! Reads the release workflows: each program a job calls is installed in that job, each `$LIB_` name
//! is defined, and the tag check of the cpan workflow behaves.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// The unpacked crate file has no `.github/`: then the tests print a message and pass.
fn present() -> bool {
    let ok = root().join(".github/workflows").is_dir();
    if !ok {
        eprintln!("no .github/workflows folder here: workflow checks skipped");
    }
    ok
}

fn workflow(name: &str) -> String {
    let p = root().join(".github/workflows").join(name);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()))
}

/// Split a workflow into (job name, job text) pairs.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn workflow_names() -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(root().join(".github/workflows"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("yml"))
        })
        .collect();
    v.sort();
    v
}

/// Names defined as `LIB_X:` (env keys) or `LIB_X=` in the text.
fn lib_names(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let s = i + p;
        let mut e = s + 4;
        while e < bytes.len()
            && (bytes[e].is_ascii_uppercase() || bytes[e].is_ascii_digit() || bytes[e] == b'_')
        {
            e += 1;
        }
        v.push(text[s..e].to_string());
        i = e;
    }
    v
}

fn is_defined(text: &str, name: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim_start();
        t.starts_with(&format!("{name}:"))
            || t.contains(&format!("{name}=")) && t.contains("GITHUB_ENV")
    })
}

#[test]
fn each_lib_name_that_is_used_is_defined() {
    if !present() {
        return;
    }
    for f in workflow_names() {
        let text = workflow(&f);
        for n in lib_names(&text) {
            assert!(
                is_defined(&text, &n),
                "{f}: the name {n} is used and not defined"
            );
        }
    }
}

#[test]
fn an_undefined_lib_name_is_found_and_named() {
    let text = "env:\n  LIB_A: 1\nsteps:\n  - run: echo $LIB_A $LIB_B\n";
    let bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !is_defined(text, n))
        .collect();
    assert_eq!(bad, vec!["LIB_B".to_string()]);
}

fn installed_before(job: &str, call: &str, install: &str) -> bool {
    match (job.find(call), job.find(install)) {
        (Some(c), Some(i)) => i < c,
        (None, _) => true,
        _ => false,
    }
}

#[test]
fn each_job_installs_cpanm_and_pytest_before_use() {
    if !present() {
        return;
    }
    for f in workflow_names() {
        for (name, job) in jobs(&workflow(&f)) {
            if job.contains("cpanm ") {
                let ins = "apt-get install -y cpanminus";
                assert!(
                    installed_before(&job, "cpanm --", ins),
                    "{f}/{name}: cpanm not installed first"
                );
                assert!(
                    job.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{f}/{name}: no PERL5LIB"
                );
            }
            if job.contains("-m pytest") {
                let first_use = job.find("-m pytest").unwrap();
                let ins = job
                    .find("pip install")
                    .map(|p| job[p..].lines().next().unwrap_or("").contains("pytest"));
                let pos = job.find("pip install").unwrap_or(usize::MAX);
                assert!(
                    ins == Some(true) && pos < first_use,
                    "{f}/{name}: pytest not installed before use"
                );
            }
        }
    }
}

#[test]
fn each_job_with_java_has_the_setup_java_step() {
    if !present() {
        return;
    }
    for f in workflow_names() {
        for (name, job) in jobs(&workflow(&f)) {
            let uses_java = job.lines().any(|l| {
                let t = l.trim_start();
                !t.starts_with('#')
                    && (t.contains("javac ")
                        || t.contains("java --")
                        || t.starts_with("mvn ")
                        || t.contains(" mvn "))
            });
            if uses_java {
                let s = job
                    .find("actions/setup-java@")
                    .unwrap_or_else(|| panic!("{f}/{name}: no setup-java"));
                let first = job
                    .find("mvn ")
                    .min(job.find("javac "))
                    .unwrap_or(usize::MAX);
                assert!(s < first, "{f}/{name}: setup-java is after first use");
                assert!(
                    !job.contains("JAVA_HOME_25"),
                    "{f}/{name}: machine Java name used"
                );
            }
        }
    }
}

/// The `run:` text of the step "Check version and skip existing `MetaCPAN` release".
fn tag_step() -> String {
    let text = workflow("cpan.yml");
    let at = text
        .find("name: Check version and skip existing")
        .expect("step");
    let rest = &text[at..];
    let r = rest.find("        run: |\n").expect("run") + "        run: |\n".len();
    let mut out = String::new();
    for line in rest[r..].lines() {
        if let Some(rest) = line.strip_prefix("          ") {
            out.push_str(rest);
            out.push('\n');
        } else {
            break;
        }
    }
    out
}

fn run_tag(tag: &str) -> bool {
    let dir = std::env::temp_dir().join(format!(
        "wf-tag-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("artifact")).unwrap();
    fs::create_dir_all(dir.join("bin")).unwrap();
    fs::write(dir.join("artifact/Math-RiceMath-Knots-v0.2.0.tar.gz"), "").unwrap();
    fs::write(dir.join("bin/curl"), "#!/bin/sh\nprintf 200\n").unwrap();
    // File modes exist only on Unix; elsewhere the stub runs through the shell without an exec bit.
    #[cfg(unix)]
    fs::set_permissions(dir.join("bin/curl"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(dir.join("script.sh"), tag_step()).unwrap();
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let st = Command::new("bash")
        .args(["-e", "script.sh"])
        .current_dir(&dir)
        .env("PATH", path)
        .env("REF_NAME", tag)
        .env("GITHUB_OUTPUT", dir.join("out"))
        .output()
        .unwrap();
    st.status.success()
}

#[test]
fn tag_step_accepts_matching_tags_and_rejects_others() {
    if !present() {
        return;
    }
    assert!(run_tag("v0.2.0"));
    assert!(run_tag("perl-v0.2.0"));
    assert!(!run_tag("v0.2.1"));
}
