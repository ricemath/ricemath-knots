//! README checks for the crate page: user text first, ordered sections, no repository-work text.

#[cfg(test)]
mod common;
#[cfg(test)]
mod tool_present;

#[cfg(unix)]
use tool_present::tool_present;

const README: &str = include_str!("../README.md");

/// Returns the byte offset of the line that is exactly `heading`.
fn heading_at(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given the README, when reading its first line, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-knots"));
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap();
    assert!(
        intro.starts_with("**Languages:**"),
        "the Languages line follows the title"
    );
}

#[test]
fn readme_sections_come_in_user_order() {
    // Given the README, when locating its main headings, then they are in the order of the user page.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = heading_at(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let install = heading_at("## Install").unwrap();
    let quick = heading_at("## Quick start").unwrap();
    assert!(README.find("**Languages:**").unwrap() < install);
    let add = README
        .find("cargo add ricemath-knots")
        .expect("cargo add line");
    assert!(install < add && add < quick);
    assert!(README.ends_with("<!-- user-page -->\n"));
}

#[test]
fn readme_describes_the_library_before_install() {
    // Given the shared description, when reading the introduction, then it appears before Install.
    let reference =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md");
    // The published crate omits the shared text for the repository's language pages.
    if !reference.is_file() {
        return;
    }
    let words = std::fs::read_to_string(reference).unwrap();
    let description = words.split_once("## In plain words\n\n").unwrap().1;
    let description = description.split_once("\n## Words to know").unwrap().0;
    let introduction = README.split_once("\n## Install").unwrap().0;
    assert!(introduction.contains(description.trim()));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when searching it, then no factory, branch, owner or publish-state text occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_gives_each_function_a_full_section() {
    // Given the root re-exports, when reading the README, then each function has all its parts.
    let root = include_str!("../src/lib.rs");
    let mut functions = 0;
    for export in root.split("pub use ").skip(1) {
        let (statement, _) = export.split_once(';').unwrap();
        let Some((_, items)) = statement.split_once("::{") else {
            continue;
        };
        for item in items.trim_end_matches('}').split(',').map(str::trim) {
            if !item.starts_with(char::is_lowercase) {
                continue;
            }
            let (_, after) = README
                .split_once(&format!("\n### `{item}`\n"))
                .unwrap_or_else(|| panic!("section for {item}"));
            let section = after.split("\n### ").next().unwrap();
            let section = section.split("\n## ").next().unwrap();
            for part in [
                "**In plain words:**",
                "**Call:**",
                "**Inputs:**",
                "**Result:**",
                "**Errors:**",
                "**Example:**",
                "**Method:**",
            ] {
                assert!(section.contains(part), "{item} lacks {part}");
            }
            assert!(section.contains(&format!("pub fn {item}(")), "{item} call");
            assert!(section.contains("\n- `") && section.contains("; unit "));
            let call = section.split_once("**Call:**").unwrap().1;
            let call = call.split("**Inputs:**").next().unwrap();
            if call.contains("-> Result<") {
                let errors = section.split_once("**Errors:**").unwrap().1;
                let errors = errors.split("**Example:**").next().unwrap();
                assert!(
                    errors.contains("Error::"),
                    "{item} must name its error variants"
                );
            }
            functions += 1;
        }
    }
    assert!(functions > 0);
}

#[test]
fn readme_has_release_dates_and_footer() {
    // Given the README, when searching it, then release notes have dates and the footer is present.
    assert!(README.contains("**0.1.1** (2026-12-08)"));
    assert!(README.contains("**0.1.2** (2026-12-14)"));
    assert!(README.contains("**0.1.0** (2026-12-08)"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Licensed under the [MIT licence]"));
}

#[test]
fn readme_names_the_supported_rust_version() {
    // Given the crate's minimum Rust version, when installing, then the page states it.
    let manifest = include_str!("../Cargo.toml");
    let version = manifest.split_once("rust-version = \"").unwrap().1;
    let version = version.split('"').next().unwrap();
    assert!(README.contains(&format!("Rust {version}")));
}

#[test]
#[cfg(unix)]
fn readme_is_checked_by_the_user_page_checker() {
    // Given the repository README, when the gate runs this test, then the page checker accepts it.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let checker = root.join("tools/check_pages.py");
    // The published crate omits the repository-wide page checker and the other language pages.
    if !checker.is_file() {
        return;
    }
    if !tool_present("python3", "--version") {
        return;
    }
    for arguments in [Some("--self-test"), None] {
        let result = match std::process::Command::new("python3")
            .arg("-I")
            .arg(&checker)
            .args(arguments)
            .current_dir(root)
            .output()
        {
            Ok(output) => output,
            Err(error) => {
                eprintln!("SKIP: cannot start python3: {error}");
                return;
            }
        };
        assert!(
            result.status.success(),
            "page checker failed: {}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
