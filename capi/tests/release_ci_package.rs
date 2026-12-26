//! Checks that release-ci.yml tests the unpacked crate package in each of the three jobs.
//! It reads a file of the repository, so the platforms do not run it; tools/gate.sh does.

use std::fs;
use std::path::Path;

type R<T> = Result<T, Box<dyn core::error::Error>>;

fn workflow() -> R<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    Ok(fs::read_to_string(&path)?)
}

/// The text of one job: from its `  name:` line to the next job or the end.
fn job<'a>(text: &'a str, name: &str) -> R<&'a str> {
    let start = text.find(&format!("\n  {name}:\n")).ok_or("no such job")?;
    let rest = text.get(start + 1..).ok_or("bad offset")?;
    let end = rest
        .lines()
        .skip(1)
        .scan(0_usize, |at, line| {
            let here = *at;
            *at += line.len() + 1;
            Some((here, line))
        })
        .find(|(_, l)| l.starts_with("  ") && !l.starts_with("   ") && l.trim_end().ends_with(':'))
        .map_or(rest.len(), |(at, _)| {
            at + rest.lines().next().map_or(0, |l| l.len() + 1)
        });
    Ok(rest.get(..end).ok_or("bad end")?)
}

#[test]
fn each_job_tests_the_unpacked_package() -> R<()> {
    // Given release-ci.yml, when reading the three jobs, then each packs, unpacks and tests there.
    let text = workflow()?;
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name)?;
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: package"
        );
        assert!(body.contains("tar -xzf"), "{name}: unpack");
        assert!(
            body.contains("${LIB_CRATE}-*"),
            "{name}: crate name from LIB_CRATE"
        );
    }
    assert!(job(&text, "emulated")?.contains("cross test --release --target ${{ matrix.target }}"));
    assert!(job(&text, "emulated")?.contains("CROSS_CONFIG"));
    Ok(())
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() -> R<()> {
    // Given the native and Alpine jobs, when reading them, then each fails unless one .crate file exists.
    let text = workflow()?;
    for name in ["native", "musl"] {
        assert!(
            job(&text, name)?.contains("expected exactly one .crate file"),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn windows_path_goes_through_cygpath() -> R<()> {
    // Given the native job, when the runner is Windows, then the folder path is converted by cygpath.
    let body = workflow()?;
    let native = job(&body, "native")?;
    assert!(native.contains("RUNNER_OS\" = Windows"));
    assert!(native.contains("cygpath -u"));
    Ok(())
}

#[test]
fn cross_config_has_the_native_runner_for_the_two_qemu_targets() -> R<()> {
    // Given .github/cross.toml, when reading it, then s390x and powerpc64le use the native runner.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml");
    let text = fs::read_to_string(path)?;
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = text
            .split("[target.")
            .find(|t| t.starts_with(target))
            .ok_or("no table")?;
        assert!(table.contains("runner = \"native\""), "{target}");
    }
    Ok(())
}
