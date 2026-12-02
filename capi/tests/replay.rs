//! Replay every exact fixture through independent core inputs and the exported C API.
use core::{cmp::Ordering, ptr};
use ricemath_knots::{BraidWord, LaurentPoly, PdCode, Poly2};
use ricemath_knots_capi::*;
use std::{collections::BTreeMap, time::Instant};

trait Exact {
    fn exact(&self) -> Vec<i128>;
}
macro_rules! scalar {
    ($($t:ty),*) => { $(impl Exact for $t {
        fn exact(&self) -> Vec<i128> { vec![i128::try_from(*self).unwrap()] }
    })* };
}
scalar!(usize, i32, u64, u128, bool);
impl Exact for Ordering {
    fn exact(&self) -> Vec<i128> {
        vec![match self { Self::Less => -1, Self::Equal => 0, Self::Greater => 1 }]
    }
}
impl Exact for LaurentPoly {
    fn exact(&self) -> Vec<i128> {
        self.low_exponent().map_or_else(Vec::new, |low| {
            let mut v = vec![i128::from(low)];
            v.extend(self.coefficients().iter().copied().map(i128::from));
            v
        })
    }
}
impl Exact for RmKnotsLaurent {
    fn exact(&self) -> Vec<i128> {
        if self.len == 0 { return Vec::new(); }
        let mut v = vec![i128::from(self.low)];
        v.extend(self.coeffs[..usize::try_from(self.len).unwrap()].iter().copied().map(i128::from));
        v
    }
}
fn window(coefficient: impl Fn(i32, i32) -> i64) -> Vec<i128> {
    let mut bounds: Option<(i32, i32, i32, i32)> = None;
    for a in -32..=31 {
        for b in -12..=19 {
            if coefficient(a, b) != 0 {
                bounds = Some(bounds.map_or((a, a, b, b), |(al, ah, bl, bh)|
                    (al.min(a), ah.max(a), bl.min(b), bh.max(b))));
            }
        }
    }
    let Some((al, ah, bl, bh)) = bounds else { return Vec::new(); };
    let mut v = vec![al.into(), bl.into(), (ah - al + 1).into(), (bh - bl + 1).into()];
    for a in al..=ah {
        for b in bl..=bh { v.push(coefficient(a, b).into()); }
    }
    v
}
impl Exact for Poly2 {
    fn exact(&self) -> Vec<i128> { window(|a, b| self.coefficient(a, b)) }
}
impl Exact for Box<RmKnotsPoly2> {
    fn exact(&self) -> Vec<i128> {
        window(|a, b| self.coeffs[usize::try_from(a + 32).unwrap()][usize::try_from(b + 12).unwrap()])
    }
}
impl Exact for PdCode {
    fn exact(&self) -> Vec<i128> {
        let mut v = vec![i128::try_from(self.crossing_count()).unwrap()];
        for (k, c) in self.crossings().iter().enumerate() {
            v.extend(c.iter().copied().map(i128::from));
            v.push(self.sign(k).unwrap().into());
        }
        v
    }
}
impl Exact for RmKnotsPd {
    fn exact(&self) -> Vec<i128> {
        let mut v = vec![self.count.into()];
        for k in 0..usize::try_from(self.count).unwrap() {
            v.extend(self.crossings[k].iter().copied().map(i128::from));
            v.push(self.signs[k].into());
        }
        v
    }
}
impl Exact for BraidWord {
    fn exact(&self) -> Vec<i128> {
        let mut v = vec![i128::try_from(self.strands()).unwrap()];
        v.extend(self.letters().iter().copied().map(i128::from));
        v
    }
}
impl Exact for RmKnotsBraid {
    fn exact(&self) -> Vec<i128> {
        let mut v = vec![self.strands.into()];
        v.extend(self.letters[..usize::try_from(self.len).unwrap()].iter().copied().map(i128::from));
        v
    }
}
impl Exact for (u64, u64) {
    fn exact(&self) -> Vec<i128> {
        (u128::from(self.0) + (u128::from(self.1) << 64)).exact()
    }
}
fn integers(text: &str) -> Vec<i128> {
    if text == "-" { Vec::new() } else { text.split(';').map(|n| n.parse().unwrap()).collect() }
}
struct Row<'a> {
    function: &'a str,
    pd: &'a str,
    braid: &'a str,
    ints: Vec<i128>,
    error: &'a str,
    oracle: Vec<i128>,
}
impl Row<'_> {
    fn pd(&self) -> (RmKnotsPd, Result<PdCode, Fault>) {
        let crossings: Vec<[u8; 4]> = if self.pd == "-" { Vec::new() } else {
            self.pd.split(';').map(|c| {
                let labels: Vec<u8> = c.split(',').map(|n| n.parse().unwrap()).collect();
                labels.try_into().unwrap()
            }).collect()
        };
        let mut c = RmKnotsPd { count: crossings.len().try_into().unwrap(), crossings: [[0; 4]; 64], signs: [0; 64] };
        for (dst, src) in c.crossings.iter_mut().zip(&crossings) { *dst = *src; }
        (c, PdCode::new(&crossings).map_err(|e| fault_at(&e, 0)))
    }
    fn braid(&self, k: usize) -> (RmKnotsBraid, Result<BraidWord, Fault>) {
        let (n, letters) = self.braid.split('|').nth(k).unwrap().split_once(':').unwrap();
        let n: usize = n.parse().unwrap();
        let letters: Vec<i8> = letters.split(',').filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect();
        let mut c = RmKnotsBraid { strands: n.try_into().unwrap(), len: letters.len().try_into().unwrap(), letters: [0; 64] };
        for (dst, src) in c.letters.iter_mut().zip(&letters) { *dst = *src; }
        (c, BraidWord::new(n, &letters).map_err(|e| fault_at(&e, k)))
    }
}
fn detail(code: i32) -> RmKnotsErrorDetail {
    RmKnotsErrorDetail { code, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
fn check<O: Exact + Clone + PartialEq>(
    row: &Row<'_>, core: Result<Vec<i128>, Fault>, marker: O,
    mut call: impl FnMut(&mut O, *mut RmKnotsErrorDetail) -> i32,
) -> (i32, Vec<String>) {
    let mut failures = Vec::new();
    let mut d = RmKnotsErrorDetail { code: -99, set: 31, expected: 1, found: 2, index: 3,
        expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] };
    let mut out = marker.clone();
    let code = call(&mut out, &raw mut d);
    let expected = core.as_ref().err().map_or_else(|| detail(0), Fault::detail);
    if code != expected.code { failures.push(format!("code {code}, expected {}", expected.code)); }
    // Compare floating fields by bits as well, so success requires all-zero fields.
    if d != expected || d.expected_value.to_bits() != expected.expected_value.to_bits()
        || d.found_value.to_bits() != expected.found_value.to_bits() {
        failures.push("error detail differs".into());
    }
    match core {
        Ok(value) => {
            if row.error != "-" || code != 0 || out.exact() != value || value != row.oracle {
                failures.push("C/core/oracle values differ".into());
            }
        }
        Err(_) => {
            let kind = if row.error.starts_with("InvalidInput:") { 1 } else if row.error == "NoValue" { 2 } else { 0 };
            if code & 255 != kind || kind == 0 || out != marker {
                failures.push("error kind or untouched output differs".into());
            }
            let mut fresh = marker.clone();
            if call(&mut fresh, ptr::null_mut()) != code || fresh != marker {
                failures.push("null detail retry differs or wrote output".into());
            }
        }
    }
    (code, failures)
}
fn replay(row: &Row<'_>) -> (i32, Vec<String>) {
    let _ = row;
    panic!("C replay dispatch is not implemented yet")
}
#[test]
fn replay_exact() {
    let start = Instant::now();
    let mut lines = include_str!("../../tests/fixtures/exact.tsv").lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|c| *c == name).unwrap();
    let mut counts = BTreeMap::new();
    let mut errors = [0; 3];
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), columns.len());
        let row = Row { function: fields[col("function")], pd: fields[col("pd")], braid: fields[col("braid")],
            ints: integers(fields[col("ints")]), error: fields[col("error")], oracle: integers(fields[col("o")]) };
        let (code, differences) = replay(&row);
        rows += 1;
        *counts.entry(row.function).or_insert(0) += 1;
        if code != 0 { errors[usize::try_from(code & 255).unwrap()] += 1; }
        if !differences.is_empty() {
            failures.push(format!("{} {}: {}", row.function, fields[col("case")], differences.join(", ")));
        }
    }
    println!("{rows} replayed rows, {} error rows ({} InvalidInput, {} NoValue), {} functions, {:.3} seconds",
        errors[1] + errors[2], errors[1], errors[2], counts.len(), start.elapsed().as_secs_f64());
    assert!(failures.is_empty(), "{} failed rows:\n{}", failures.len(), failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
    assert_eq!((rows, counts.len(), errors), (1853, 20, [0, 320, 2]));
    assert!(counts.values().all(|n| *n > 0));
}
