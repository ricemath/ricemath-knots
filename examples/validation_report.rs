//! Prints the validation report of the 20 functions as JSON: each function is called on each
//! of its rows of `tests/fixtures/exact.tsv` through the crate root path. The keys are sorted
//! and the layout is fixed; the gate compares the output with `docs/validation-report.json`.
//!
//! For each function: `rows`, `error_rows` (rows that gave the expected error), `equal_o`
//! (rows whose value equals the column `o`) and `x_rows` (rows with a column `x` that the value
//! equals). A failed row is printed on standard error and the exit code is 1.

#[path = "../tests/common/mod.rs"]
#[expect(
    dead_code,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stderr,
    clippy::unwrap_used,
    reason = "shared test helper reused by the validation report example"
)]
mod common;

use std::io::Write as _;
use std::process::ExitCode;

use common::{Row, Table};
use ricemath_knots as knots;
use ricemath_knots::Error;

/// A function under test, with the same shape as the closures of the test files.
type Call = fn(&Row<'_>) -> Result<Vec<i128>, Error>;

/// An integer argument of the row; a missing or wrong one is refused as `ints`.
fn arg<T: TryFrom<i128>>(row: &Row<'_>, k: usize) -> Result<T, Error> {
    row.ints()
        .get(k)
        .and_then(|v| T::try_from(*v).ok())
        .ok_or(Error::InvalidInput {
            name: "ints",
            reason: "no such integer argument",
        })
}

/// The 20 functions, sorted by name.
const FUNCTIONS: [(&str, Call); 20] = [
    ("alexander_polynomial", |r| {
        knots::alexander_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("braid_closure", |r| {
        knots::braid_closure(&r.braid(0)?).map(|p| common::pd(&p))
    }),
    ("braids_equal", |r| {
        knots::braids_equal(&r.braid(0)?, &r.braid(1)?).map(common::flag)
    }),
    ("component_count", |r| {
        Ok(common::one(knots::component_count(&r.pd()?)))
    }),
    ("conway_polynomial", |r| {
        knots::conway_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("exponent_sum", |r| {
        Ok(common::one(knots::exponent_sum(&r.braid(0)?)))
    }),
    ("fox_coloring_count", |r| {
        knots::fox_coloring_count(&r.pd()?, arg(r, 0)?).map(common::one)
    }),
    ("handle_reduce", |r| {
        knots::handle_reduce(&r.braid(0)?).map(|w| common::braid(&w))
    }),
    ("homfly_polynomial", |r| {
        knots::homfly_polynomial(&r.pd()?).map(|p| common::poly2(&p))
    }),
    ("is_alternating", |r| {
        Ok(common::flag(knots::is_alternating(&r.pd()?)))
    }),
    ("is_tricolorable", |r| {
        Ok(common::flag(knots::is_tricolorable(&r.pd()?)))
    }),
    ("is_trivial_braid", |r| {
        knots::is_trivial_braid(&r.braid(0)?).map(common::flag)
    }),
    ("jones_polynomial", |r| {
        knots::jones_polynomial(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("kauffman_bracket", |r| {
        knots::kauffman_bracket(&r.pd()?).map(|p| common::laurent(&p))
    }),
    ("knot_determinant", |r| {
        knots::knot_determinant(&r.pd()?).map(common::one)
    }),
    ("linking_number", |r| {
        knots::linking_number(&r.pd()?, arg(r, 0)?, arg(r, 1)?).map(common::one)
    }),
    ("mirror", |r| Ok(common::pd(&knots::mirror(&r.pd()?)))),
    ("seifert_circle_count", |r| {
        Ok(common::one(knots::seifert_circle_count(&r.pd()?)))
    }),
    ("sigma_compare", |r| {
        knots::sigma_compare(&r.braid(0)?, &r.braid(1)?).map(common::order)
    }),
    ("writhe", |r| Ok(common::one(knots::writhe(&r.pd()?)))),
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
    row.get(table.col(column)).map_or("", String::as_str)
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
            let equal_o = *value == common::exact(o);
            let equal_x = x != "-" && *value == common::exact(x);
            counts.equal_o += usize::from(equal_o);
            counts.x_rows += usize::from(equal_x);
            equal_o && (x == "-" || equal_x)
        } else {
            false
        };
        if !ok {
            failures.push(format!(
                "failed row: {}\ngot {got:?}",
                fields.join("\t")
            ));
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
    format!("{{\n  \"functions\": {{\n{}\n  }}\n}}\n", functions.join(",\n"))
}

fn main() -> ExitCode {
    let table = Table::read_file("exact.tsv");
    let mut failures = Vec::new();
    let entries: Vec<(&str, Counts)> = FUNCTIONS
        .iter()
        .map(|(name, call)| (*name, run(&table, name, *call, &mut failures)))
        .collect();
    // A fixture function that the list above does not call would be missing from the report.
    for fields in &table.rows {
        let name = field(&table, fields, "function");
        if !FUNCTIONS.iter().any(|(known, _)| *known == name) {
            failures.push(format!("row of an unknown function: {name}"));
        }
    }
    if !failures.is_empty() {
        let mut err = std::io::stderr().lock();
        for failure in &failures {
            // The exit code reports the failure even if standard error is closed.
            let _ = writeln!(err, "{failure}");
        }
        return ExitCode::FAILURE;
    }
    match std::io::stdout().write_all(report(&entries).as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
