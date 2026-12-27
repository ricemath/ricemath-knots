//! Compiles each C example of docs/c-api.md after the set-up block of that page.

use std::{fs, path::PathBuf, process::Command};

const PAGE: &str = "docs/c-api.md";
const SETUP_MARK: &str = "<!-- set-up of the examples of this page -->";
const OUTPUT_MARK: &str = "<!-- output of capi/examples/functions.c -->";

/// Returns the code of the C block that follows `marker` after optional blank lines.
fn block_after<'a>(page: &'a str, marker: &str) -> Option<&'a str> {
    let at = page.find(marker)? + marker.len();
    let rest = page[at..].trim_start().strip_prefix("```c\n")?;
    let (code, _) = rest.split_once("```")?;
    Some(code)
}

/// Returns the code of each C block that the output marker of functions.c follows.
fn examples(page: &str) -> Vec<&str> {
    page.split("```c\n")
        .skip(1)
        .filter_map(|after| {
            let (code, rest) = after.split_once("```")?;
            rest.trim_start().starts_with(OUTPUT_MARK).then_some(code)
        })
        .collect()
}

/// Compiles `program` to an object file with the C99 flags of the gate. Returns the compiler errors.
fn compiles(root: &str, program: &str, name: &str) -> Result<(), String> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("c_api_examples");
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join(format!("{name}.c"));
    fs::write(&source, program).unwrap();
    // -Wno-unused-function: the set-up helpers are shared, and one example uses only some of them.
    let out = Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-Wno-unused-function",
        ])
        .arg("-I")
        .arg(format!("{root}/capi/include"))
        .arg("-c")
        .arg(&source)
        .arg("-o")
        .arg(dir.join(format!("{name}.o")))
        .output()
        .unwrap();
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

#[test]
fn c_examples_compile_after_the_set_up_of_the_page() {
    // Given the page with its set-up block, when each example is put after that block, then each compiles.
    let root = env!("CARGO_MANIFEST_DIR");
    let page = fs::read_to_string(format!("{root}/{PAGE}")).unwrap();
    let setup =
        block_after(&page, SETUP_MARK).expect("docs/c-api.md has no set-up block for its examples");
    let found = examples(&page);
    assert!(!found.is_empty(), "docs/c-api.md has no examples");
    for (index, body) in found.iter().enumerate() {
        let program = format!("{setup}{body}    return 0;\n}}\n");
        if let Err(errors) = compiles(root, &program, &format!("example_{index}")) {
            panic!("example {index} does not compile:\n{errors}");
        }
    }
}
