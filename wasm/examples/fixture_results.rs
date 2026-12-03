//! Native results of every fixture row, as the lines that `wasm/tests/replay.mjs` replays under Node.
//!
//! Each row of the fixture files calls the function of the module crate once. Stdout has one line per row,
//! `R`, file, function number, case, arguments, results, status, detail field (tab between the fields; the
//! lists are f64 values as 16 hex digits of `to_bits`, `-` for none), and last `END <count>`. A row that
//! does not give its expected value or error, or a `BadCall`, is a failure: stderr and exit code 1.
use core::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_knots_wasm::call;
use ricemath_knots_wasm::FUNCTION_NAMES;

const FILES: [(&str, &str); 7] = [
    ("exact", include_str!("../../tests/fixtures/exact.tsv")),
    ("adequacy", include_str!("../../tests/data/adequacy.tsv")),
    ("arf", include_str!("../../tests/data/arf.tsv")),
    (
        "braid_index",
        include_str!("../../tests/data/braid_index.tsv"),
    ),
    ("burau", include_str!("../../tests/data/burau.tsv")),
    (
        "coloring_mod",
        include_str!("../../tests/data/coloring_mod.tsv"),
    ),
    ("kinks", include_str!("../../tests/data/kinks.tsv")),
];

fn number(text: &str) -> Result<f64, String> {
    let n = text.parse::<i64>().map_err(|e| e.to_string())?;
    match i32::try_from(n) {
        Ok(small) => Ok(f64::from(small)),
        Err(_) => u32::try_from(n)
            .map(f64::from)
            .map_err(|_| format!("integer {text:?} out of range")),
    }
}

fn list(field: &str, outer: char, inner: Option<char>) -> Result<Vec<f64>, String> {
    let mut v = Vec::new();
    if field == "-" || field.is_empty() {
        return Ok(v);
    }
    for part in field.split(outer) {
        match inner {
            Some(c) => {
                for x in part.split(c) {
                    v.push(number(x)?);
                }
            }
            None => v.push(number(part)?),
        }
    }
    Ok(v)
}

fn braid(text: &str) -> Result<(f64, Vec<f64>), String> {
    let (n, letters) = text
        .split_once(':')
        .ok_or_else(|| format!("bad braid {text:?}"))?;
    Ok((number(n)?, list(letters, ',', None)?))
}

fn length(v: &[f64]) -> Result<f64, String> {
    let n = u32::try_from(v.len()).map_err(|e| e.to_string())?;
    Ok(f64::from(n))
}

/// The argument list of a function, in the layout of `docs/wasm.md`.
fn arguments(function: usize, pd: &str, braids: &str, ints: &str) -> Result<Vec<f64>, String> {
    let mut v = Vec::new();
    let mut words = Vec::new();
    if braids != "-" {
        for b in braids.split('|') {
            words.push(braid(b)?);
        }
    }
    match (function, words.as_slice()) {
        (4 | 5 | 10 | 11 | 14, [(n, letters), ..]) => {
            v.push(*n);
            v.extend(letters);
        }
        (12 | 13, [(na, a), (nb, b)]) => {
            v.extend([length(a)?, *na]);
            v.extend(a);
            v.push(*nb);
            v.extend(b);
        }
        (4 | 5 | 10..=14, _) => return Err(format!("bad braids {braids:?}")),
        _ => {
            v.extend(list(ints, ';', None)?);
            v.extend(list(pd, ';', Some(','))?);
        }
    }
    Ok(v)
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_owned();
    }
    let mut s = String::new();
    for (i, x) in v.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let _ = write!(s, "{:016x}", x.to_bits());
    }
    s
}

/// The detail field as text, from the C characters of the record.
fn text(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn run() -> Result<String, String> {
    let mut out = String::new();
    let mut count = 0_usize;
    for (file, content) in FILES {
        let mut lines = content.lines().filter(|l| !l.starts_with('#'));
        lines.next();
        for line in lines {
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, case, pd, braids, ints, error, ..] = fields.as_slice() else {
                return Err(format!("{file}: bad row {line:?}"));
            };
            let at = format!("{file} {name} {case}");
            let function = FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == name.as_bytes())
                .ok_or_else(|| format!("{at}: unknown function"))?;
            if *error == "InvalidInput:out" {
                // The module has no caller-sized output buffer, so this native-API row has no call.
                continue;
            }
            let args = match arguments(function, pd, braids, ints) {
                Ok(a) => a,
                Err(e) => return Err(format!("{at}: {e}")),
            };
            let mut result = Vec::new();
            let number = u32::try_from(function).map_err(|e| e.to_string())?;
            let outcome = call(number, &args, &mut result);
            let (status, detail) = match (outcome, *error) {
                (Ok(()), "-") => (0, "-".to_owned()),
                (Err(ricemath_knots_wasm::Fault::Core(c)), want) if want != "-" => {
                    let d = c.detail();
                    let field = text(&d.field);
                    let ok = match want.strip_prefix("InvalidInput:") {
                        Some(n) => d.code & 0xff == 1 && field == n,
                        None => want == "NoValue" && d.code & 0xff == 2,
                    };
                    if !ok {
                        return Err(format!("{at}: expected {want}, got {}", d.code));
                    }
                    let shown = if field.is_empty() {
                        "-".to_owned()
                    } else {
                        field
                    };
                    (d.code, shown)
                }
                (got, want) => return Err(format!("{at}: expected {want}, got {got:?}")),
            };
            let _ = writeln!(
                out,
                "R\t{file}\t{function}\t{case}\t{}\t{}\t{status}\t{detail}",
                hex(&args),
                hex(&result)
            );
            count += 1;
        }
    }
    let _ = writeln!(out, "END {count}");
    Ok(out)
}

fn main() -> ExitCode {
    match run() {
        Ok(out) => match std::io::stdout().write_all(out.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}
