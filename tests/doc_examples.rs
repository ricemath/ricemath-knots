//! Executable README and guide examples, and checks that the pages contain their tested bodies.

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

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given README Rust blocks, when compared with this file, then every body is tested.
    assert_eq!(tested_blocks(include_str!("../README.md")), 1);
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
                let row = format!("| `{item}` |");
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
fn readme_and_guide_links_resolve_inside_repository() {
    // Given README and guide links, when resolving each path, then every target exists inside the repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for after in text.split("](").skip(1) {
            let (target, _) = after.split_once(')').unwrap();
            let path = target.split('#').next().unwrap();
            let resolved = if path.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(path)
            };
            let resolved = resolved
                .canonicalize()
                .unwrap_or_else(|error| panic!("{}: {target}: {error}", page.display()));
            assert!(resolved.starts_with(&root), "outside repository: {target}");
        }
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
