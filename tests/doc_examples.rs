//! Executable README and guide examples, and checks that the pages contain their tested bodies.

#[cfg(test)]
mod common;
#[cfg(test)]
mod tool_present;

use tool_present::tool_present;

/// Counts the Rust blocks of `page`, and checks that each body is in this file.
fn tested_blocks(page: &str) -> usize {
    let tests = include_str!("doc_examples.rs");
    let blocks = page.split("```rust\n").skip(1);
    blocks
        .map(|after| {
            let (body, _) = after.split_once("```").unwrap();
            let indented: String = body.lines().flat_map(|l| ["    ", l, "\n"]).collect();
            assert!(tests.contains(&indented), "example has no matching test");
        })
        .count()
}

/// Extracts each runnable example and the output block immediately after it.
fn readme_examples(page: &str) -> Vec<(&str, &str)> {
    page.split("```rust\n")
        .skip(1)
        .map(|after| {
            let (body, after) = after.split_once("```").unwrap();
            let after = after.trim_start();
            let output = after.strip_prefix("```text\n").expect("example output");
            let (output, _) = output.split_once("```").unwrap();
            (body, output)
        })
        .collect()
}

/// Builds one program from the examples, with a marker between their outputs.
fn example_program(examples: &[(&str, &str)]) -> (String, String) {
    use core::fmt::Write;
    let mut source = String::new();
    let mut expected = String::new();
    for (index, (body, output)) in examples.iter().enumerate() {
        writeln!(
            source,
            "fn example_{index}() -> Result<(), ricemath_knots::Error> {{"
        )
        .unwrap();
        source.push_str(body);
        if body.contains("fn main() ->") {
            source.push_str("main()?;\n");
        } else if body.contains("fn main() {") {
            source.push_str("main();\n");
        }
        source.push_str("Ok(())\n}\n");
        writeln!(expected, "example {index}").unwrap();
        expected.push_str(output);
    }
    source.push_str("fn main() -> Result<(), ricemath_knots::Error> {\n");
    for index in 0..examples.len() {
        writeln!(source, "println!(\"example {index}\"); example_{index}()?;").unwrap();
    }
    source.push_str("Ok(())\n}\n");
    (source, expected)
}

/// Extracts the Rust body and the later printed result from each worked example.
fn worked_examples(page: &str) -> Vec<(&str, &str)> {
    page.split("```rust\n")
        .skip(1)
        .map(|after| {
            let (body, after) = after.split_once("```").expect("Rust block end");
            let (_, after) = after.split_once("```text\n").expect("example output");
            let (output, _) = after.split_once("```").expect("output block end");
            (body, output)
        })
        .collect()
}

/// Removes only the scratch directory created by this test.
struct ExampleDirectory(std::path::PathBuf);

impl Drop for ExampleDirectory {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn readme_examples_print_the_documented_output() {
    // Given README code and output blocks, when compiled and run, then stdout matches exactly.
    use std::{fs, process::Command};
    let examples = readme_examples(include_str!("../README.md"));
    assert_eq!(examples.len(), 33);
    let (source, expected) = example_program(&examples);
    let scratch = ExampleDirectory(
        std::env::temp_dir().join(format!("ricemath-readme-examples-{}", std::process::id())),
    );
    fs::create_dir(&scratch.0).unwrap();
    let library = scratch.0.join("libricemath_knots.rlib");
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let compile_library = Command::new(&rustc)
        .args([
            "--edition=2024",
            "--crate-name=ricemath_knots",
            "--crate-type=rlib",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .arg("-o")
        .arg(&library)
        .output()
        .unwrap();
    assert!(
        compile_library.status.success(),
        "{}",
        String::from_utf8_lossy(&compile_library.stderr)
    );
    // Linking an executable needs the C compiler as the linker on Unix; without it, only the Rust part ran.
    if cfg!(unix) && !tool_present("cc", "--version") {
        return;
    }
    let program = scratch.0.join("examples.rs");
    let executable = scratch
        .0
        .join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    fs::write(&program, source).unwrap();
    let compiled = Command::new(rustc)
        .args(["--edition=2024", "--extern"])
        .arg(format!("ricemath_knots={}", library.display()))
        .arg(&program)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let result = Command::new(executable).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
}

#[test]
fn worked_examples_print_the_documented_output() {
    // Given worked examples and output blocks, when compiled and run, then stdout matches exactly.
    use std::{fs, process::Command};
    let page_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/examples.md");
    if !page_path.exists() {
        eprintln!("worked examples page is not included in this package");
        return;
    }
    let page = fs::read_to_string(page_path).unwrap();
    let examples = worked_examples(&page);
    assert!(examples.len() >= 3);
    let (source, expected) = example_program(&examples);
    let scratch = ExampleDirectory(
        std::env::temp_dir().join(format!("ricemath-worked-examples-{}", std::process::id())),
    );
    fs::create_dir(&scratch.0).unwrap();
    let library = scratch.0.join("libricemath_knots.rlib");
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let compile_library = Command::new(&rustc)
        .args([
            "--edition=2024",
            "--crate-name=ricemath_knots",
            "--crate-type=rlib",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .arg("-o")
        .arg(&library)
        .output()
        .unwrap();
    assert!(
        compile_library.status.success(),
        "{}",
        String::from_utf8_lossy(&compile_library.stderr)
    );
    if cfg!(unix) && !tool_present("cc", "--version") {
        return;
    }
    let program = scratch.0.join("examples.rs");
    let executable = scratch
        .0
        .join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    fs::write(&program, source).unwrap();
    let compiled = Command::new(rustc)
        .args(["--edition=2024", "--extern"])
        .arg(format!("ricemath_knots={}", library.display()))
        .arg(&program)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let result = Command::new(executable).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
}

#[test]
fn readme_output_extraction_keeps_whitespace_and_example_boundaries() {
    // Given two examples, when extracting, then output whitespace and order stay intact.
    let page = "```rust,ignore\nnot a program\n```\n\n```rust\nfn main() {}\n```\n\n```text\n first \n\n```\n\n```rust\nprintln!(\"next\");\n```\n\n```text\nnext\n```\n";
    let examples = readme_examples(page);
    assert_eq!(
        examples,
        [
            ("fn main() {}\n", " first \n\n"),
            ("println!(\"next\");\n", "next\n")
        ]
    );
    let (_, expected) = example_program(&examples);
    assert_eq!(expected, "example 0\n first \n\nexample 1\nnext\n");
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given README Rust blocks, when compared with this file, then every body is tested.
    assert_eq!(tested_blocks(include_str!("../README.md")), 33);
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when reading the index, then each free function has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let index =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/guide/index.md"))
            .unwrap();
    let mut functions = 0;
    for export in root.split("pub use ").skip(1) {
        let (statement, _) = export.split_once(';').unwrap();
        let Some((_, items)) = statement.split_once("::{") else {
            continue;
        };
        for item in items.trim_end_matches('}').split(',').map(str::trim) {
            if item.starts_with(char::is_lowercase) {
                let row = format!("| [`{item}`](#{item}) |");
                assert_eq!(readme.matches(&row).count(), 1, "index row for {item}");
                assert!(index.contains(&format!("`{item}`")), "guide map for {item}");
                functions += 1;
            }
        }
    }
    assert!(functions > 0);
}

#[test]
fn alexander_conway_polynomials_and_knot_determinant_block_1() -> Result<(), ricemath_knots::Error>
{
    use ricemath_knots::{
        Error, PdCode, alexander_polynomial, conway_polynomial, knot_determinant,
    };
    let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])?;
    let delta = alexander_polynomial(&trefoil)?;
    let nabla = conway_polynomial(&trefoil)?;
    let det = knot_determinant(&trefoil)?;
    println!("t^{:?}: {:?}", delta.low_exponent(), delta.coefficients());
    println!("z^{:?}: {:?}", nabla.low_exponent(), nabla.coefficients());
    println!("determinant {det}");
    // Delta = t^-1 - 1 + t and nabla = 1 + z^2.
    assert_eq!(delta.coefficients(), &[1, -1, 1]);
    assert_eq!(nabla.coefficients(), &[1, 0, 1]);
    assert_eq!(det, 3);
    Ok::<(), Error>(())
}

#[test]
fn braid_word_problem_and_dehornoy_order_block_1() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{
        BraidWord, Error, braid_closure, braids_equal, exponent_sum, handle_reduce,
        is_trivial_braid, sigma_compare, writhe,
    };
    // +i is the Artin generator sigma_i; -i is its inverse.
    let a = BraidWord::new(3, &[1, 2, 1])?;
    let b = BraidWord::new(3, &[2, 1, 2])?;
    let reduced = handle_reduce(&BraidWord::new(3, &[1, 2, -1])?)?;
    println!(
        "equal {}, order {:?}",
        braids_equal(&a, &b)?,
        sigma_compare(&a, &b)?
    );
    println!("reduced {:?}", reduced.letters());
    assert!(braids_equal(&a, &b)?);
    assert_eq!(reduced.letters(), &[-2, 1, 2]);
    assert!(!is_trivial_braid(&a)?);
    let empty = BraidWord::new(3, &[])?;
    assert_eq!(sigma_compare(&empty, &a)?, core::cmp::Ordering::Less);
    let closure = braid_closure(&a)?;
    println!("exponent sum {}", exponent_sum(&a));
    assert_eq!(writhe(&closure), exponent_sum(&a));
    Ok::<(), Error>(())
}

#[test]
fn component_count_writhe_and_linking_number_block_1() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{Error, PdCode, component_count, linking_number, writhe};
    let hopf = PdCode::new(&[[3, 2, 4, 1], [2, 3, 1, 4]])?;
    let components = component_count(&hopf);
    let w = writhe(&hopf);
    let lk = linking_number(&hopf, 0, 1)?;
    println!("components {components}, writhe {w}, linking number {lk}");
    assert_eq!((components, w, lk), (2, 2, 1));
    Ok::<(), Error>(())
}

#[test]
fn homfly_pt_polynomial_block_1() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{Error, PdCode, homfly_polynomial};
    let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])?;
    let p = homfly_polynomial(&trefoil)?;
    println!(
        "v exponents {:?}, z exponents {:?}",
        p.v_range(),
        p.z_range()
    );
    // P = 2 v^2 - v^4 + v^2 z^2; arguments are (v exponent, z exponent).
    let terms = [
        p.coefficient(2, 0),
        p.coefficient(4, 0),
        p.coefficient(2, 2),
    ];
    println!("coefficients {terms:?}");
    assert_eq!(terms, [2, -1, 1]);
    Ok::<(), Error>(())
}

#[test]
fn kauffman_bracket_and_jones_polynomial_block_1() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{Error, PdCode, jones_polynomial, kauffman_bracket};
    let trefoil = PdCode::new(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])?;
    let bracket = kauffman_bracket(&trefoil)?;
    let jones = jones_polynomial(&trefoil)?;
    println!(
        "A^{:?}: {:?}",
        bracket.low_exponent(),
        bracket.coefficients()
    );
    println!("s^{:?}: {:?}", jones.low_exponent(), jones.coefficients());
    // V = t + t^3 - t^4, stored in s = t^(1/2).
    assert_eq!(
        [
            jones.coefficient(2),
            jones.coefficient(6),
            jones.coefficient(8)
        ],
        [1, 1, -1]
    );
    assert_eq!(
        [
            bracket.coefficient(-7),
            bracket.coefficient(-3),
            bracket.coefficient(5)
        ],
        [1, -1, -1]
    );
    Ok::<(), Error>(())
}

#[test]
fn guide_rust_blocks_match_executable_examples() {
    // Given guide pages, when compared with this file, then every Rust body is tested.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let text = std::fs::read_to_string(&path).unwrap();
            let count = tested_blocks(&text);
            if path.file_name().unwrap() != "index.md" {
                assert!(count > 0, "no example in {}", path.display());
            }
        }
    }
}

#[test]
fn readme_task_groups_have_indexed_guides() {
    // Given README task links, when opening the guide index, then every group has a page and an entry.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let groups = include_str!("../README.md")
        .lines()
        .filter(|line| line.starts_with("- ["));
    for group in groups {
        let Some((_, after)) = group.split_once("](docs/guide/") else {
            continue;
        };
        let (page, _) = after.split_once(')').unwrap();
        assert!(root.join("docs/guide").join(page).is_file(), "{page}");
        assert!(
            index.contains(&format!("]({page})")),
            "index entry for {page}"
        );
    }
}

#[test]
fn fox_colourings_and_tricolourability_block_1() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{
        BraidWord, Error, PdCode, braid_closure, fox_coloring_count, is_tricolorable,
    };
    let word = BraidWord::new(2, &[1, 1, 1])?;
    let knot = braid_closure(&word)?;
    let p = 3;
    let count = fox_coloring_count(&knot, p)?;
    println!("Fox {p}-colourings, including constant ones: {count}");
    assert!(count > u128::from(p));
    assert!(is_tricolorable(&knot));
    let unknot = PdCode::unknot();
    assert_eq!(fox_coloring_count(&unknot, p)?, u128::from(p));
    assert!(!is_tricolorable(&unknot));
    assert!(matches!(
        fox_coloring_count(&knot, 4),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    Ok::<(), Error>(())
}

#[test]
fn mirror_seifert_circles_and_alternating_diagrams_block_1() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{
        BraidWord, Error, PdCode, braid_closure, is_alternating, mirror, seifert_circle_count,
        writhe,
    };
    let word = BraidWord::new(2, &[1, 1, 1])?;
    let knot = braid_closure(&word)?;
    let image = mirror(&knot);
    println!("Seifert circles: {}", seifert_circle_count(&knot));
    assert_eq!(seifert_circle_count(&knot), word.strands());
    assert_eq!(writhe(&image), -writhe(&knot));
    assert_eq!(mirror(&image).crossings(), knot.crossings());
    assert!(is_alternating(&knot));
    assert!(is_alternating(&image));
    let unknot = PdCode::unknot();
    assert_eq!(seifert_circle_count(&unknot), 1);
    assert!(is_alternating(&unknot));
    assert_eq!(mirror(&unknot).crossings(), unknot.crossings());
    Ok::<(), Error>(())
}

// GENERATED-EXAMPLES
// Each README example block has a copy in a test below. `println!` writes to a buffer. The test
// compares the buffer with the printed-result block that follows the example in the README.
use core::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

macro_rules! println {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        OUT.with(|o| {
            o.borrow_mut().push_str(&line);
            o.borrow_mut().push('\n');
        });
    }};
}

/// Returns the printed-result block that follows the `n`-th Rust example block of the README.
fn expected(n: usize) -> &'static str {
    let readme = include_str!("../README.md");
    let after = readme.split("```rust\n").nth(n + 1).expect("example block");
    let (_, rest) = after
        .split_once("```\n\n```text\n")
        .expect("printed result block");
    rest.split_once("```").expect("end of result").0
}

/// Checks the text that the running example printed against the block after it.
fn check(n: usize) {
    let got = OUT.with(|o| o.borrow().clone());
    assert_eq!(got, expected(n), "printed result of README example {n}");
}

#[rustfmt::skip]
#[test]
fn readme_example_0() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{
        BraidWord, Error, braid_closure, component_count,
        jones_polynomial, writhe,
    };
    fn main() -> Result<(), Error> {
        let word = BraidWord::new(2, &[1, 1, 1])?;
        let knot = braid_closure(&word)?;
        let jones = jones_polynomial(&knot)?;
        println!("components: {}", component_count(&knot));
        println!("writhe: {}", writhe(&knot));
        println!("Jones coefficients: {:?}", jones.coefficients());
        println!("lowest power of s: {:?}", jones.low_exponent());
        Ok(())
    }
    main()?;
    check(0);
    Ok(())
}

#[test]
fn readme_example_1() {
    use ricemath_knots::BraidWord;
    fn main() {
        // Letter 3 does not exist for 2 strands.
        match BraidWord::new(2, &[1, 3]) {
            Ok(word) => println!("word with {} letters", word.len()),
            Err(error) => println!("error: {error}"),
        }
    }
    main();
    check(1);
}

#[test]
fn readme_example_2() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, component_count};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", component_count(&trefoil));
    check(2);
    Ok(())
}

#[test]
fn readme_example_3() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, writhe};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", writhe(&trefoil));
    check(3);
    Ok(())
}

#[test]
fn readme_example_4() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, linking_number};
    let hopf = braid_closure(&BraidWord::new(2, &[1, 1])?)?;
    println!("{}", linking_number(&hopf, 0, 1)?);
    check(4);
    Ok(())
}

#[test]
fn readme_example_5() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, seifert_circle_count};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", seifert_circle_count(&trefoil));
    check(5);
    Ok(())
}

#[test]
fn readme_example_6() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure};
    let word = BraidWord::new(2, &[1, 1, 1])?;
    let knot = braid_closure(&word)?;
    println!("{} crossings", knot.crossing_count());
    check(6);
    Ok(())
}

#[test]
fn readme_example_7() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, exponent_sum};
    let word = BraidWord::new(3, &[1, 2, -1, 1])?;
    println!("{}", exponent_sum(&word));
    check(7);
    Ok(())
}

#[test]
fn readme_example_8() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, handle_reduce};
    let word = BraidWord::new(3, &[1, 2, -1])?;
    let reduced = handle_reduce(&word)?;
    println!("{:?}", reduced.letters());
    check(8);
    Ok(())
}

#[test]
fn readme_example_9() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, is_trivial_braid};
    let word = BraidWord::new(2, &[1, -1])?;
    println!("{}", is_trivial_braid(&word)?);
    check(9);
    Ok(())
}

#[test]
fn readme_example_10() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braids_equal};
    let a = BraidWord::new(3, &[1, 2, 1])?;
    let b = BraidWord::new(3, &[2, 1, 2])?;
    println!("{}", braids_equal(&a, &b)?);
    check(10);
    Ok(())
}

#[test]
fn readme_example_11() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, sigma_compare};
    let a = BraidWord::new(3, &[1, 2])?;
    let b = BraidWord::new(3, &[2, 1])?;
    println!("{:?}", sigma_compare(&a, &b)?);
    check(11);
    Ok(())
}

#[test]
fn readme_example_12() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, LaurentPoly, burau_matrix};
    let word = BraidWord::new(2, &[1])?;
    let mut out = [const { LaurentPoly::zero() }; 4];
    println!("{} entries", burau_matrix(&word, &mut out)?);
    check(12);
    Ok(())
}

#[test]
fn readme_example_13() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, alexander_polynomial, braid_closure};
    let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
    let alexander = alexander_polynomial(&figure_eight)?;
    let (c, low) = (alexander.coefficients(), alexander.low_exponent());
    println!("{c:?} from t^{low:?}");
    check(13);
    Ok(())
}

#[test]
fn readme_example_14() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, conway_polynomial};
    let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
    let conway = conway_polynomial(&figure_eight)?;
    let (c, low) = (conway.coefficients(), conway.low_exponent());
    println!("{c:?} from z^{low:?}");
    check(14);
    Ok(())
}

#[test]
fn readme_example_15() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, knot_determinant};
    let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
    println!("{}", knot_determinant(&figure_eight)?);
    check(15);
    Ok(())
}

#[test]
fn readme_example_16() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, arf_invariant, braid_closure};
    let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
    println!("{}", arf_invariant(&figure_eight)?);
    check(16);
    Ok(())
}

#[test]
fn readme_example_17() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, kauffman_bracket};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    let bracket = kauffman_bracket(&trefoil)?;
    let (c, low) = (bracket.coefficients(), bracket.low_exponent());
    println!("{c:?} from A^{low:?}");
    check(17);
    Ok(())
}

#[test]
fn readme_example_18() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, jones_polynomial};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    let jones = jones_polynomial(&trefoil)?;
    let (c, low) = (jones.coefficients(), jones.low_exponent());
    println!("{c:?} from s^{low:?}");
    check(18);
    Ok(())
}

#[test]
fn readme_example_19() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, homfly_polynomial};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    let homfly = homfly_polynomial(&trefoil)?;
    println!("{:?} {:?}", homfly.v_range(), homfly.z_range());
    check(19);
    Ok(())
}

#[test]
fn readme_example_20() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, braid_index_lower_bound};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", braid_index_lower_bound(&trefoil)?);
    check(20);
    Ok(())
}

#[test]
fn readme_example_21() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, is_alternating};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", is_alternating(&trefoil));
    check(21);
    Ok(())
}

#[test]
fn readme_example_22() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, kink_count};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", kink_count(&trefoil));
    check(22);
    Ok(())
}

#[test]
fn readme_example_23() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, remove_kinks};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    let (clean, dropped) = remove_kinks(&trefoil)?;
    let n = clean.crossing_count();
    println!("{n} crossings, {dropped} circles dropped");
    check(23);
    Ok(())
}

#[test]
fn readme_example_24() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, mirror, writhe};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    let image = mirror(&trefoil);
    println!("{}", writhe(&image));
    check(24);
    Ok(())
}

#[test]
fn readme_example_25() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, is_plus_adequate};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", is_plus_adequate(&trefoil));
    check(25);
    Ok(())
}

#[test]
fn readme_example_26() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, is_minus_adequate};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", is_minus_adequate(&trefoil));
    check(26);
    Ok(())
}

#[test]
fn readme_example_27() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, all_a_state_circles, braid_closure};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", all_a_state_circles(&trefoil));
    check(27);
    Ok(())
}

#[test]
fn readme_example_28() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, all_b_state_circles, braid_closure};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", all_b_state_circles(&trefoil));
    check(28);
    Ok(())
}

#[test]
fn readme_example_29() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, fox_coloring_count};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", fox_coloring_count(&trefoil, 3)?);
    check(29);
    Ok(())
}

#[test]
fn readme_example_30() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, fox_coloring_count_mod};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", fox_coloring_count_mod(&trefoil, 4)?);
    check(30);
    Ok(())
}

#[test]
fn readme_example_31() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, is_fox_colorable};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", is_fox_colorable(&trefoil, 3)?);
    check(31);
    Ok(())
}

#[test]
fn readme_example_32() -> Result<(), ricemath_knots::Error> {
    use ricemath_knots::{BraidWord, braid_closure, is_tricolorable};
    let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
    println!("{}", is_tricolorable(&trefoil));
    check(32);
    Ok(())
}
