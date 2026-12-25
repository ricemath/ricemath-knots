//! Every function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason.

/// Functions with no reference rows, each with the reason. A function with reference rows
/// belongs in the report. A fault found by a new entry goes here with the words "open fault"
/// and the numbers.
const NOT_IN_REPORT: [(&str, &str); 0] = [];

fn read(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The function names of the headings `### name` (a heading with `::` is a constructor).
fn documented() -> Vec<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .map(str::to_string)
        .collect()
}

/// The keys of the report, one per line of the form `    "name": {`.
fn reported() -> Vec<String> {
    read("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.strip_prefix("    \""))
        .filter_map(|l| l.split_once("\": {").map(|(n, _)| n.to_string()))
        .collect()
}

/// Given the documented functions, when each is looked up, then it is in the report or in the list.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let (report, docs) = (reported(), documented());
    assert!(docs.len() >= 31, "functions page not read: {docs:?}");
    for name in &docs {
        let listed = NOT_IN_REPORT.iter().any(|(n, _)| n == name);
        assert!(
            report.contains(name) || listed,
            "{name} is neither in the report nor in NOT_IN_REPORT"
        );
    }
}

/// Given the list, when a name is also in the report, then it is an error; each has a reason.
#[test]
fn the_list_and_the_report_do_not_overlap() {
    let report = reported();
    for (name, reason) in NOT_IN_REPORT {
        assert!(!report.iter().any(|n| n == name), "{name} is in both");
        assert!(!reason.trim().is_empty(), "{name} has no reason");
    }
}

/// Given the report, then each key is a documented function.
#[test]
fn every_reported_function_is_documented() {
    let docs = documented();
    for name in reported() {
        assert!(docs.contains(&name), "{name} has no section on the page");
    }
}
