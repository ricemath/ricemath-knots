//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay_exact`] runs one function over all its rows of `tests/fixtures/exact.tsv` and asks
//! for equality. The rules of the routes O and X are written in the header of the fixture file
//! and in the doc of the helper. The helper collects every failed check and panics at the end
//! with the text `failed rows` and the list. `tests/replay_guard.rs` proves that the helper
//! rejects wrong results.
//!
//! A function under test is given as a closure `|r: &Row|` that returns the result as a
//! vector of integers. [`Row::pd`] gives the PD code of the row (through `PdCode::new`, so a
//! refused code gives its error), [`Row::braid`] the first or second braid word (through
//! `BraidWord::new`), [`Row::ints`] the integer arguments. Helpers turn results into vectors:
//! [`laurent`], [`poly2`], [`pd`], [`braid`], [`one`], [`flag`], [`order`]. Example:
//! `|r| Ok(common::one(ricemath_knots::diagram::writhe(&r.pd()?)))`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! `common_helpers_are_used` below names every helper, so no helper is dead code in a test
//! file that uses only some of them.

use core::cmp::Ordering;
use std::fs;
use std::path::PathBuf;

use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode, Poly2};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// The input fields of one row.
pub(crate) struct Row<'a> {
    /// The field `pd`.
    pub(crate) pd: &'a str,
    /// The field `braid`.
    pub(crate) braid: &'a str,
    /// The field `ints`.
    pub(crate) ints: &'a str,
}

impl Row<'_> {
    /// The PD code of the row through `PdCode::new` (`-`: the unknot code).
    pub(crate) fn pd(&self) -> Result<PdCode, Error> {
        PdCode::new(&crossings(self.pd))
    }

    /// The braid word `k` (0 or 1) of the row through `BraidWord::new`.
    pub(crate) fn braid(&self, k: usize) -> Result<BraidWord, Error> {
        let text = self
            .braid
            .split('|')
            .nth(k)
            .unwrap_or_else(|| panic!("no braid {k} in {:?}", self.braid));
        let (n, letters) = text
            .split_once(':')
            .unwrap_or_else(|| panic!("bad braid {text:?}"));
        let letters: Vec<i8> = letters
            .split(',')
            .filter(|l| !l.is_empty())
            .map(|l| {
                l.parse()
                    .unwrap_or_else(|e| panic!("bad letter {l:?}: {e}"))
            })
            .collect();
        BraidWord::new(n.parse().unwrap(), &letters)
    }

    /// The integer arguments (`-` is none).
    pub(crate) fn ints(&self) -> Vec<i128> {
        exact(self.ints)
    }
}

/// The crossings of a PD field `a,b,c,d;a,b,c,d` (`-`: none).
pub(crate) fn crossings(field: &str) -> Vec<[u8; 4]> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(';')
        .map(|c| {
            let v: Vec<u8> = c.split(',').map(|x| x.parse().unwrap()).collect();
            <[u8; 4]>::try_from(v).unwrap_or_else(|v| panic!("bad crossing {v:?}"))
        })
        .collect()
}

/// The exact integers of a field with `;` between them (`-` is none).
pub(crate) fn exact(field: &str) -> Vec<i128> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(';')
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| panic!("bad integer {v:?}: {e}"))
        })
        .collect()
}

/// A Laurent polynomial as its lowest exponent and its coefficients (empty for zero).
pub(crate) fn laurent(p: &LaurentPoly) -> Vec<i128> {
    let Some(low) = p.low_exponent() else {
        return Vec::new();
    };
    let mut v = vec![i128::from(low)];
    v.extend(p.coefficients().iter().map(|c| i128::from(*c)));
    v
}

/// A `Poly2` as `vlo; zlo; vn; zn;` and the coefficients row-major (`v` outer).
pub(crate) fn poly2(p: &Poly2) -> Vec<i128> {
    let (Some((vlo, vhi)), Some((zlo, zhi))) = (p.v_range(), p.z_range()) else {
        return Vec::new();
    };
    let mut v = vec![
        i128::from(vlo),
        i128::from(zlo),
        i128::from(vhi - vlo + 1),
        i128::from(zhi - zlo + 1),
    ];
    for a in vlo..=vhi {
        for b in zlo..=zhi {
            v.push(i128::from(p.coefficient(a, b)));
        }
    }
    v
}

/// A PD code as `n`, then `a; b; c; d; sign` per crossing.
pub(crate) fn pd(p: &PdCode) -> Vec<i128> {
    let mut v = vec![i128::try_from(p.crossing_count()).unwrap()];
    for (x, c) in p.crossings().iter().enumerate() {
        v.extend(c.iter().map(|e| i128::from(*e)));
        v.push(i128::from(p.sign(x).unwrap()));
    }
    v
}

/// A braid word as its strand count, then its letters.
pub(crate) fn braid(b: &BraidWord) -> Vec<i128> {
    let mut v = vec![i128::try_from(b.strands()).unwrap()];
    v.extend(b.letters().iter().map(|l| i128::from(*l)));
    v
}

/// One count as a vector.
pub(crate) fn one<V: TryInto<i128>>(v: V) -> Vec<i128> {
    vec![
        v.try_into()
            .unwrap_or_else(|_| panic!("a count above i128")),
    ]
}

/// A bool as 0 or 1.
pub(crate) fn flag(b: bool) -> Vec<i128> {
    vec![i128::from(b)]
}

/// An ordering as -1, 0 or 1.
pub(crate) fn order(o: Ordering) -> Vec<i128> {
    vec![match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }]
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
}

/// Checks an error row: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
/// `Error::InvalidInput` with that name.
fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Replays every row of the function `function` of `exact.tsv` through `f(row)`.
///
/// - Column `error`: as in [`error_ok`].
/// - Route O, other rows: the result equals `o` (the same length, every integer equal).
/// - Route X: the result equals `x` where the row has `x` (the generator checked `x == o`).
pub(crate) fn replay_exact<F: Fn(&Row<'_>) -> Result<Vec<i128>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read_file("exact.tsv");
    let (cf, cc, cp, cb, ci) = (
        t.col("function"),
        t.col("case"),
        t.col("pd"),
        t.col("braid"),
        t.col("ints"),
    );
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let at = format!("{} {function} case={} ints={}", t.name, r[cc], r[ci]);
        let row = Row {
            pd: &r[cp],
            braid: &r[cb],
            ints: &r[ci],
        };
        let got = f(&row);
        if r[ce] != "-" {
            report.error_rows += 1;
            if !error_ok(&r[ce], &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        match got {
            Ok(y) => {
                if y != exact(&r[co]) {
                    failures.push(format!("{at}: route O: got {y:?}, oracle {}", r[co]));
                }
                if r[cx] != "-" {
                    report.x_rows += 1;
                    if y != exact(&r[cx]) {
                        failures.push(format!("{at}: route X: got {y:?}, x {}", r[cx]));
                    }
                }
            }
            Err(err) => failures.push(format!("{at}: expected a value, got the error {err:?}")),
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// Names every helper, so that none is dead code in a test file that uses only some.
#[test]
fn common_helpers_are_used() {
    assert!(Table::read_file("exact.tsv").rows.len() > 1000);
    assert_eq!(exact("-").len() + crossings("-").len(), 0);
    assert_eq!(exact("-4;5"), vec![-4, 5]);
    let row = Row {
        pd: "3,2,4,1;2,3,1,4",
        braid: "2:1,1|3:",
        ints: "0;1",
    };
    let hopf = row.pd().unwrap();
    assert_eq!(pd(&hopf), vec![2, 3, 2, 4, 1, 1, 2, 3, 1, 4, 1]);
    assert_eq!(braid(&row.braid(0).unwrap()), vec![2, 1, 1]);
    assert!(row.braid(1).unwrap().is_empty());
    assert_eq!(row.ints(), vec![0, 1]);
    let p = LaurentPoly::from_coefficients(-1, &[1, 0, 2]).unwrap();
    assert_eq!(laurent(&p), vec![-1, 1, 0, 2]);
    assert_eq!(laurent(&LaurentPoly::zero()), Vec::<i128>::new());
    let mut q = Poly2::zero();
    assert_eq!(poly2(&q), Vec::<i128>::new());
    q.add_term(3, 1, -1).unwrap();
    q.add_term(1, 2, 0).unwrap();
    assert_eq!(poly2(&q), vec![1, -1, 2, 2, 3, 0, 0, 1]);
    assert_eq!(one(7_u64), vec![7]);
    assert_eq!(flag(true), vec![1]);
    assert_eq!(order(Ordering::Less), vec![-1]);
    finish("none", &[]);
    let e = replay_exact("writhe", |r| {
        Ok(one(ricemath_knots::diagram::writhe(&r.pd()?)))
    });
    assert!(e.rows > 0);
    assert_eq!(Report::default().rows, 0);
    assert!(error_ok::<()>(
        "NoValue",
        &Err(Error::NoValue { reason: "x" })
    ));
}
