//! Executable README examples and checks that the README contains their tested bodies.

#[cfg(test)]
mod common;

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{
        BraidWord, Error, braid_closure, component_count, jones_polynomial, writhe,
    };
    let word = BraidWord::new(2, &[1, 1, 1])?;
    let knot = braid_closure(&word)?;
    let jones = jones_polynomial(&knot)?;
    assert_eq!(component_count(&knot), 1);
    assert_eq!(writhe(&knot), 3);
    assert!(!jones.is_zero());
    Ok::<(), Error>(())
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given README Rust blocks, when compared with this file, then every body is tested.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut count = 0;
    for after in readme.split("```rust\n").skip(1) {
        let (body, _) = after.split_once("```").unwrap();
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            tests.contains(&indented),
            "README example has no matching test"
        );
        count += 1;
    }
    assert_eq!(count, 1);
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when reading the index, then each free function has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let mut functions = 0;
    for export in root.split("pub use ").skip(1) {
        let (statement, _) = export.split_once(';').unwrap();
        let Some((_, items)) = statement.split_once("::{") else {
            continue;
        };
        for item in items.trim_end_matches('}').split(',').map(str::trim) {
            if item.starts_with(char::is_lowercase) {
                let row = format!("| `{item}` |");
                assert_eq!(readme.matches(&row).count(), 1, "index row for {item}");
                functions += 1;
            }
        }
    }
    assert!(functions > 0);
}
