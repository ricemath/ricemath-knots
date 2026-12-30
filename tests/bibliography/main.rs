//! `tools/bibliography.py --check` fails, and names the function and what to write, for each
//! error of the register; a good small sample passes and `--write` is stable.

#[path = "../tool_present/mod.rs"]
mod tool_present;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

const WORKS: &str = "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"A title\"\n\
year = 2000\ncontainer = \"Journal\"\nchecked = \"no\"\n";
const FUNCTIONS: &str = "[\"foo\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#foo\"\n\
refs = [ { work = \"smith2000\", locator = \"p. 3\", read = \"direct\", role = \"formula\" } ]\n\n\
[\"bar\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#bar\"\n";
const METHODS: &str =
    "# Methods\n\n## foo\n\nfoo calculates one thing.\n\n## bar\n\n**Definition.** bar is bar.\n";
const SOURCE: &str = "/// Docs of foo.\npub fn foo() {}\n\n/// Docs of bar.\n#[must_use]\npub fn bar() -> u8 {\n    1\n}\n";

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("parent")).expect("create folder");
    fs::write(path, text).expect("write file");
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(script())
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .expect("start python3");
    let text =
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    (out.status.success(), text)
}

/// A small good repository, with the generated files already written.
fn sample(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bibliography-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "src/a.rs", SOURCE);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCTIONS);
    put(&root, "docs/bibliography/first-gaps.txt", "");
    put(&root, "docs/missing-citations.txt", "");
    put(&root, "docs/methods/a.md", METHODS);
    assert!(run(&root, "--write").0, "write failed");
    root
}

/// Run the check on a changed sample; it must fail and the message must hold `needle`.
fn fails_with(tag: &str, change: impl FnOnce(&Path), needle: &str) {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample(tag);
    change(&root);
    let (ok, text) = run(&root, "--check");
    let _ = fs::remove_dir_all(&root);
    assert!(!ok, "the check passed but must fail: {text}");
    assert!(text.contains(needle), "message lacks {needle:?}: {text}");
}

#[test]
fn good_sample_passes_and_write_is_stable() {
    // Given a complete small register, when the check runs, then it passes; --write twice changes nothing.
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample("good");
    let (ok, text) = run(&root, "--check");
    let before = fs::read_to_string(root.join("src/a.rs")).expect("read");
    assert!(run(&root, "--write").0);
    let after = fs::read_to_string(root.join("src/a.rs")).expect("read");
    let _ = fs::remove_dir_all(&root);
    assert!(ok, "{text}");
    assert_eq!(before, after);
    assert!(after.contains("/// # References"));
}

#[test]
fn function_without_entry_fails_and_is_named() {
    // Given a new public function with no entry, when the check runs, then it fails and names it.
    fails_with(
        "noentry",
        |r| put(r, "src/a.rs", &format!("{SOURCE}\npub fn baz() {{}}\n")),
        "baz: no entry",
    );
}

#[test]
fn read_none_function_must_be_in_the_gap_list() {
    // Given a function whose only ref has read none, when it is not in the gap list, then it fails.
    fails_with(
        "readnone",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCTIONS.replace("direct", "none"),
            );
        },
        "foo: is not complete",
    );
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    // Given a gap name that is not in first-gaps.txt, when the check runs, then it fails.
    fails_with(
        "firstgaps",
        |r| put(r, "docs/missing-citations.txt", "zzz\tnext part\n"),
        "zzz: in docs/missing-citations.txt but not in first-gaps.txt",
    );
}

#[test]
fn complete_function_in_gap_list_fails() {
    // Given a complete function in the gap list, when the check runs, then it fails.
    fails_with(
        "completegap",
        |r| {
            put(r, "docs/missing-citations.txt", "bar\treason\n");
            put(r, "docs/bibliography/first-gaps.txt", "bar\n");
        },
        "bar: is complete",
    );
}

#[test]
fn name_not_in_src_fails() {
    // Given an entry for a name that is not in src/, when the check runs, then it fails.
    fails_with(
        "nosrc",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &format!(
                    "{FUNCTIONS}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#bar\"\n"
                ),
            );
        },
        "ghost: no such public function in src/",
    );
}

#[test]
fn ref_to_unknown_work_fails() {
    // Given a ref that names no work, when the check runs, then it fails.
    fails_with(
        "nowork",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCTIONS.replace("smith2000", "nobody1999"),
            );
        },
        "nobody1999",
    );
}

#[test]
fn via_and_heading_and_locator_are_required() {
    // Given read via with no via key, a missing heading, or a direct ref with no locator, then it fails.
    fails_with(
        "via",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCTIONS.replace("\"direct\"", "\"via\""),
            );
        },
        "needs via = a key",
    );
    fails_with(
        "heading",
        |r| {
            put(
                r,
                "docs/methods/a.md",
                "# Methods\n\n## bar\n\n**Definition.** bar.\n",
            );
        },
        "foo: write method",
    );
    fails_with(
        "locator",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCTIONS.replace("p. 3", "missing"),
            );
        },
        "needs a locator",
    );
}

#[test]
fn written_file_that_differs_fails() {
    // Given a source file with a hand-edited References block, when the check runs, then it fails.
    fails_with(
        "differs",
        |r| {
            put(
                r,
                "src/a.rs",
                "/// Docs of foo.\n///\n/// # References\n///\n/// - hand edit\npub fn foo() {}\n\n/// Docs of bar.\n#[must_use]\npub fn bar() -> u8 {\n    1\n}\n",
            );
        },
        "src/a.rs: differs from the generated text",
    );
}

#[test]
fn check_writes_the_files_that_are_not_in_git() {
    // Given a works.bib edited by hand, when the check runs, then it passes and writes the file again.
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample("made");
    put(&root, "docs/bibliography/works.bib", "hand edit\n");
    let (ok, text) = run(&root, "--check");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).expect("read");
    let _ = fs::remove_dir_all(&root);
    assert!(ok, "{text}");
    assert!(bib.contains("smith2000"), "{bib}");
}

#[test]
fn spec_citation_may_not_say_more_than_the_register() {
    // Given a spec citation with read direct for a work that the register says nobody read, it fails.
    fails_with(
        "spec",
        |r| {
            put(
                r,
                "docs/bibliography/functions.toml",
                &FUNCTIONS.replace("direct", "none"),
            );
            put(r, "docs/missing-citations.txt", "foo\treason\n");
            put(r, "docs/bibliography/first-gaps.txt", "foo\n");
            put(
                r,
                "spec/a.yaml",
                "citations:\n  - source: \"Smith\"\n    work: smith2000\n    locator: \"p. 3\"\n    read: direct\n",
            );
            assert!(run(r, "--write").0);
        },
        "says read: direct; the register says less",
    );
}
