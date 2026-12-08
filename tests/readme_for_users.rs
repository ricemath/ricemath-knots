//! README checks for the crate page: user text first, ordered sections, no repository-work text.

#[cfg(test)]
mod common;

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
    assert!(!intro.starts_with('#'), "an introduction follows the title");
}

#[test]
fn readme_sections_come_in_user_order() {
    // Given the README, when locating its main headings, then Install, Example and Citations are in order.
    let install = heading_at("## Install").expect("## Install");
    let example = heading_at("## Example").expect("## Example");
    let citations = heading_at("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let add = README
        .find("cargo add ricemath-knots")
        .expect("cargo add line");
    assert!(install < add && add < example);
    if let Some(other) = heading_at("## Other languages") {
        assert!(example < other && other < citations);
    }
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
fn readme_lists_each_language_with_status_and_document() {
    // Given the Other languages section, when reading each header, then it has a status and its document link.
    let start = heading_at("## Other languages").expect("## Other languages");
    let end = heading_at("## Citations and licence").unwrap();
    let section = README.get(start..end).unwrap();
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### JavaScript and WebAssembly", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    for (header, document) in languages {
        let (_, after) = section
            .split_once(&format!("{header}\n"))
            .unwrap_or_else(|| panic!("missing {header}"));
        let body = after.split("\n### ").next().unwrap();
        let status = body.contains("Status: complete, not yet published.")
            || body.contains("Status: partial.");
        assert!(status, "status for {header}");
        assert!(
            body.contains(&format!("See [{document}]({document}).")),
            "link for {header}"
        );
    }
    assert_eq!(section.matches("\n### ").count(), languages.len());
}
