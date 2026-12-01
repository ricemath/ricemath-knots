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
        let indented: String = body.lines().map(|line| format!("    {line}\n")).collect();
        assert!(tests.contains(&indented), "README example has no matching test");
        count += 1;
    }
    assert_eq!(count, 1);
}
