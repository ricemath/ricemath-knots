//! Prints the validation report of the documented functions that have reference rows as JSON: each function is called on each
//! of its rows of `tests/fixtures/exact.tsv` through the crate root path. The keys are sorted
//! and the layout is fixed; the gate compares the output with `docs/validation-report.json`.
//!
//! For each function: `rows`, `error_rows` (rows that gave the expected error), `equal_o`
//! (rows whose value equals the column `o`) and `x_rows` (rows with a column `x` that the value
//! equals). A failed row is printed on standard error and the exit code is 1.

/// Fallible fixture parsing and result encoding for this executable.
mod common {
    use core::cmp::Ordering;
    use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode, Poly2};

    fn invalid(name: &'static str) -> Error {
        Error::InvalidInput {
            name,
            reason: "malformed fixture field",
        }
    }

    pub(super) struct Table {
        columns: Vec<String>,
        pub(super) rows: Vec<Vec<String>>,
    }

    impl Table {
        pub(super) fn read_file(name: &str) -> Result<Self, String> {
            Self::read_in("tests/fixtures", name)
        }

        /// Reads a table of the folder `dir` (relative to the crate root).
        pub(super) fn read_in(dir: &str, name: &str) -> Result<Self, String> {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(dir)
                .join(name);
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            Self::parse(name, &text)
        }

        pub(super) fn parse(name: &str, text: &str) -> Result<Self, String> {
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let columns: Vec<String> = lines
                .next()
                .ok_or_else(|| format!("{name}: no column line"))?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows = lines
                .map(|l| {
                    let fields: Vec<String> = l.split('\t').map(str::to_string).collect();
                    if fields.len() == columns.len() {
                        Ok(fields)
                    } else {
                        Err(format!("{name}: bad row {l:?}"))
                    }
                })
                .collect::<Result<_, _>>()?;
            let table = Self { columns, rows };
            for column in ["function", "pd", "braid", "ints", "error", "o", "x"] {
                if table.col(column).is_none() {
                    return Err(format!("{name}: no column {column}"));
                }
            }
            Ok(table)
        }

        /// Adds the rows of `other`, which must have the same columns.
        pub(super) fn extend(&mut self, other: Self) -> Result<(), String> {
            if self.columns != other.columns {
                return Err("tables with different columns".to_string());
            }
            self.rows.extend(other.rows);
            Ok(())
        }

        pub(super) fn col(&self, column: &str) -> Option<usize> {
            self.columns.iter().position(|c| c == column)
        }
    }

    pub(super) struct Row<'a> {
        pub(super) pd: &'a str,
        pub(super) braid: &'a str,
        pub(super) ints: &'a str,
    }

    impl Row<'_> {
        pub(super) fn pd(&self) -> Result<PdCode, Error> {
            let crossings = if self.pd == "-" {
                Vec::new()
            } else {
                self.pd
                    .split(';')
                    .map(|c| {
                        let values = c
                            .split(',')
                            .map(|x| x.parse::<u8>().map_err(|_| invalid("pd")))
                            .collect::<Result<Vec<_>, _>>()?;
                        <[u8; 4]>::try_from(values).map_err(|_| invalid("pd"))
                    })
                    .collect::<Result<Vec<_>, _>>()?
            };
            PdCode::new(&crossings)
        }

        /// The integer fields of the column `ints`.
        pub(super) fn ints(&self) -> Result<Vec<i128>, Error> {
            exact(self.ints)
        }

        pub(super) fn braid(&self, k: usize) -> Result<BraidWord, Error> {
            let text = self
                .braid
                .split('|')
                .nth(k)
                .ok_or_else(|| invalid("braid"))?;
            let (n, letters) = text.split_once(':').ok_or_else(|| invalid("braid"))?;
            let letters = letters
                .split(',')
                .filter(|l| !l.is_empty())
                .map(|l| l.parse::<i8>().map_err(|_| invalid("braid")))
                .collect::<Result<Vec<_>, _>>()?;
            BraidWord::new(n.parse().map_err(|_| invalid("braid"))?, &letters)
        }
    }

    pub(super) fn exact(field: &str) -> Result<Vec<i128>, Error> {
        if field == "-" {
            return Ok(Vec::new());
        }
        field
            .split(';')
            .map(|v| v.parse().map_err(|_| invalid("ints")))
            .collect()
    }
    /// A Laurent polynomial as its lowest exponent and its coefficients (empty for zero).
    pub(super) fn laurent(p: &LaurentPoly) -> Vec<i128> {
        let Some(low) = p.low_exponent() else {
            return Vec::new();
        };
        let mut v = vec![i128::from(low)];
        v.extend(p.coefficients().iter().map(|c| i128::from(*c)));
        v
    }

    /// A `Poly2` as `vlo; zlo; vn; zn;` and the coefficients row-major (`v` outer).
    pub(super) fn poly2(p: &Poly2) -> Vec<i128> {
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
    pub(super) fn pd(p: &PdCode) -> Result<Vec<i128>, Error> {
        let mut v = one(p.crossing_count())?;
        for (x, c) in p.crossings().iter().enumerate() {
            v.extend(c.iter().map(|e| i128::from(*e)));
            v.push(i128::from(p.sign(x).ok_or_else(|| invalid("crossing"))?));
        }
        Ok(v)
    }

    /// A flag as 0 or 1.
    pub(super) fn flag(b: bool) -> Vec<i128> {
        vec![i128::from(b)]
    }

    /// A braid word as its strand count, then its letters.
    pub(super) fn braid(b: &BraidWord) -> Result<Vec<i128>, Error> {
        let mut v = one(b.strands())?;
        v.extend(b.letters().iter().map(|l| i128::from(*l)));
        Ok(v)
    }

    /// One count as a vector.
    pub(super) fn one<V: TryInto<i128>>(v: V) -> Result<Vec<i128>, Error> {
        v.try_into().map(|v| vec![v]).map_err(|_| invalid("count"))
    }

    /// An ordering as -1, 0 or 1.
    pub(super) fn order(o: Ordering) -> Vec<i128> {
        vec![match o {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        }]
    }
}

use std::io::Write;
use std::process::ExitCode;

use common::{Row, Table};
use ricemath_knots as knots;
use ricemath_knots::Error;

/// A function under test, with the same shape as the closures of the test files.
type Call = fn(&Row<'_>) -> Result<Vec<i128>, Error>;

/// An integer argument of the row; a missing or wrong one is refused as `ints`.
fn arg<T: TryFrom<i128>>(row: &Row<'_>, k: usize) -> Result<T, Error> {
    common::exact(row.ints)?
        .get(k)
        .and_then(|v| T::try_from(*v).ok())
        .ok_or(Error::InvalidInput {
            name: "ints",
            reason: "no such integer argument",
        })
}

/// The unreduced Burau matrix: the strand count, then for each entry the number of
/// coefficients and the polynomial. The column `ints` may give a wrong length of `out`.
fn burau(r: &Row<'_>) -> Result<Vec<i128>, Error> {
    let b = r.braid(0)?;
    let n = b.strands();
    let size = match r.ints()?.first() {
        Some(v) => usize::try_from(*v).map_err(|_| Error::InvalidInput {
            name: "ints",
            reason: "no such integer argument",
        })?,
        None => n * n,
    };
    let mut out = vec![knots::LaurentPoly::zero(); size + usize::from(size == n * n)];
    knots::burau_matrix(&b, &mut out)?;
    let mut v = common::one(n)?;
    for p in out.iter().take(size) {
        v.extend(common::one(p.coefficients().len())?);
        v.extend(common::laurent(p));
    }
    Ok(v)
}

/// The diagram without kinks, then the number of removed circles.
fn kinks(r: &Row<'_>) -> Result<Vec<i128>, Error> {
    let (pd, circles) = knots::remove_kinks(&r.pd()?)?;
    let mut v = common::pd(&pd)?;
    v.extend(common::one(circles)?);
    Ok(v)
}

/// The functions, sorted by name.
const FUNCTIONS: [(&str, Call); 31] = [
    ("alexander_polynomial", |r| {
        knots::alexander_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("all_a_state_circles", |r| {
        common::one(knots::all_a_state_circles(&r.pd()?))
    }),
    ("all_b_state_circles", |r| {
        common::one(knots::all_b_state_circles(&r.pd()?))
    }),
    ("arf_invariant", |r| {
        knots::arf_invariant(&r.pd()?).map(|v| vec![i128::from(v)])
    }),
    ("braid_closure", |r| {
        knots::braid_closure(&r.braid(0)?).and_then(|p| common::pd(&p))
    }),
    ("braid_index_lower_bound", |r| {
        knots::braid_index_lower_bound(&r.pd()?).and_then(common::one)
    }),
    ("braids_equal", |r| {
        knots::braids_equal(&r.braid(0)?, &r.braid(1)?).and_then(common::one)
    }),
    ("burau_matrix", |r| burau(r)),
    ("component_count", |r| {
        common::one(knots::component_count(&r.pd()?))
    }),
    ("conway_polynomial", |r| {
        knots::conway_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("exponent_sum", |r| {
        common::one(knots::exponent_sum(&r.braid(0)?))
    }),
    ("fox_coloring_count", |r| {
        knots::fox_coloring_count(&r.pd()?, arg(r, 0)?).and_then(common::one)
    }),
    ("fox_coloring_count_mod", |r| {
        knots::fox_coloring_count_mod(&r.pd()?, arg(r, 0)?).and_then(common::one)
    }),
    ("handle_reduce", |r| {
        knots::handle_reduce(&r.braid(0)?).and_then(|w| common::braid(&w))
    }),
    ("homfly_polynomial", |r| {
        knots::homfly_polynomial(&r.pd()?).map(|p| common::poly2(&p))
    }),
    ("is_alternating", |r| {
        common::one(knots::is_alternating(&r.pd()?))
    }),
    ("is_fox_colorable", |r| {
        knots::is_fox_colorable(&r.pd()?, arg(r, 0)?).map(|b| common::flag(b))
    }),
    ("is_minus_adequate", |r| {
        Ok(common::flag(knots::is_minus_adequate(&r.pd()?)))
    }),
    ("is_plus_adequate", |r| {
        Ok(common::flag(knots::is_plus_adequate(&r.pd()?)))
    }),
    ("is_tricolorable", |r| {
        common::one(knots::is_tricolorable(&r.pd()?))
    }),
    ("is_trivial_braid", |r| {
        knots::is_trivial_braid(&r.braid(0)?).and_then(common::one)
    }),
    ("jones_polynomial", |r| {
        knots::jones_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("kauffman_bracket", |r| {
        knots::kauffman_bracket(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("kink_count", |r| common::one(knots::kink_count(&r.pd()?))),
    ("knot_determinant", |r| {
        knots::knot_determinant(&r.pd()?).and_then(common::one)
    }),
    ("linking_number", |r| {
        knots::linking_number(&r.pd()?, arg(r, 0)?, arg(r, 1)?).and_then(common::one)
    }),
    ("mirror", |r| common::pd(&knots::mirror(&r.pd()?))),
    ("remove_kinks", |r| kinks(r)),
    ("seifert_circle_count", |r| {
        common::one(knots::seifert_circle_count(&r.pd()?))
    }),
    ("sigma_compare", |r| {
        knots::sigma_compare(&r.braid(0)?, &r.braid(1)?).map(common::order)
    }),
    ("writhe", |r| common::one(knots::writhe(&r.pd()?))),
];

/// The counts of one function.
#[derive(Default)]
struct Counts {
    rows: usize,
    error_rows: usize,
    equal_o: usize,
    x_rows: usize,
}

/// Whether the result is the error that the column `error` names.
fn error_matches(want: &str, got: &Result<Vec<i128>, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => want == "NoValue" && matches!(got, Err(Error::NoValue { .. })),
    }
}

/// The field of a row in the column `column`.
fn field<'a>(table: &Table, row: &'a [String], column: &str) -> &'a str {
    table
        .col(column)
        .and_then(|k| row.get(k))
        .map_or("", String::as_str)
}

/// Runs one function over its rows and adds a line to `failures` for each failed row.
fn run(table: &Table, name: &str, call: Call, failures: &mut Vec<String>) -> Counts {
    let mut counts = Counts::default();
    for fields in &table.rows {
        if field(table, fields, "function") != name {
            continue;
        }
        counts.rows += 1;
        let got = call(&Row {
            pd: field(table, fields, "pd"),
            braid: field(table, fields, "braid"),
            ints: field(table, fields, "ints"),
        });
        let error = field(table, fields, "error");
        let o = field(table, fields, "o");
        let x = field(table, fields, "x");
        let ok = if error != "-" {
            let ok = error_matches(error, &got);
            counts.error_rows += usize::from(ok);
            ok
        } else if let Ok(value) = &got {
            let equal_o = common::exact(o).as_ref() == Ok(value);
            let equal_x = x != "-" && common::exact(x).as_ref() == Ok(value);
            counts.equal_o += usize::from(equal_o);
            counts.x_rows += usize::from(equal_x);
            equal_o && (x == "-" || equal_x)
        } else {
            false
        };
        if !ok {
            failures.push(format!("failed row: {}\ngot {got:?}", fields.join("\t")));
        }
    }
    if counts.rows == 0 {
        failures.push(format!("no rows of {name}"));
    }
    counts
}

/// The report text.
fn report(entries: &[(&str, Counts)]) -> String {
    let functions: Vec<String> = entries
        .iter()
        .map(|(name, c)| {
            format!(
                "    \"{name}\": {{\"equal_o\": {}, \"error_rows\": {}, \"rows\": {}, \
                 \"x_rows\": {}}}",
                c.equal_o, c.error_rows, c.rows, c.x_rows
            )
        })
        .collect();
    format!(
        "{{\n  \"functions\": {{\n{}\n  }}\n}}\n",
        functions.join(",\n")
    )
}

/// Checks every row of the table: the report text, or the failed rows.
fn validate(table: &Table) -> Result<String, Vec<String>> {
    let mut failures = Vec::new();
    let entries: Vec<(&str, Counts)> = FUNCTIONS
        .iter()
        .map(|(name, call)| (*name, run(table, name, *call, &mut failures)))
        .collect();
    // A fixture function that the list above does not call would be missing from the report.
    for fields in &table.rows {
        let name = field(table, fields, "function");
        if !FUNCTIONS.iter().any(|(known, _)| *known == name) {
            failures.push(format!("row of an unknown function: {name}"));
        }
    }
    if failures.is_empty() {
        Ok(report(&entries))
    } else {
        Err(failures)
    }
}

/// Writes the report and gives exit code 0, or writes the failed rows and gives exit code 1.
fn emit(table: &Table, out: &mut impl Write, err: &mut impl Write) -> u8 {
    match validate(table) {
        Ok(text) => u8::from(out.write_all(text.as_bytes()).is_err()),
        Err(failures) => {
            for failure in &failures {
                // The exit code reports the failure even if standard error is closed.
                let _ = writeln!(err, "{failure}");
            }
            1
        }
    }
}

/// `exact.tsv` and the files of `tests/data/` as one table.
fn read_all() -> Result<Table, String> {
    let mut table = Table::read_file("exact.tsv")?;
    for name in DATA_FILES {
        table.extend(Table::read_in("tests/data", name)?)?;
    }
    Ok(table)
}

/// The reference files of `tests/data/`.
const DATA_FILES: [&str; 6] = [
    "adequacy.tsv",
    "arf.tsv",
    "braid_index.tsv",
    "burau.tsv",
    "coloring_mod.tsv",
    "kinks.tsv",
];

fn main() -> ExitCode {
    let table = match read_all() {
        Ok(table) => table,
        Err(error) => {
            let _ = writeln!(std::io::stderr().lock(), "{error}");
            return ExitCode::FAILURE;
        }
    };
    ExitCode::from(emit(
        &table,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    ))
}

/// Run with `cargo test --example validation_report`: a copy of the table in memory with one
/// changed value in the column `o` gives exit code 1 and prints the row.
#[test]
fn a_changed_o_value_gives_exit_code_1() {
    let mut table = read_all().unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(emit(&table, &mut out, &mut err), 0);
    let (error, o) = (table.col("error").unwrap(), table.col("o").unwrap());
    let row = table
        .rows
        .iter_mut()
        .find(|r| r.get(error).is_some_and(|e| e == "-"))
        .unwrap();
    // One more integer: no value of the row can equal the changed field.
    let value = row.get_mut(o).unwrap();
    *value = format!("{value};{value}");
    let changed = row.join("\t");
    out.clear();
    assert_eq!(emit(&table, &mut out, &mut err), 1);
    assert!(out.is_empty());
    assert!(String::from_utf8(err).unwrap().contains(&changed));
}

/// Given a malformed fixture table, reading it reports an error instead of panicking.
#[test]
fn malformed_tables_are_rejected() {
    assert!(Table::parse("exact.tsv", "").is_err());
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/exact.tsv"
    ))
    .unwrap();
    assert!(Table::parse("exact.tsv", "unknown\tpd\tbraid\tints\terror\to\tx").is_err());
    assert!(Table::parse("exact.tsv", &format!("{text}\nbad row")).is_err());
}

/// Given malformed input fields, parsing returns an error instead of panicking.
#[test]
fn malformed_fields_are_rejected() {
    let row = Row {
        pd: "1,2,3",
        braid: "2:bad",
        ints: "bad",
    };
    assert!(row.pd().is_err());
    assert!(row.braid(0).is_err());
    assert!(row.braid(1).is_err());
    assert!(arg::<u8>(&row, 0).is_err());
    assert!(common::exact("bad").is_err());
}
