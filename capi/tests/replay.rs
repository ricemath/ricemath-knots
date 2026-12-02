//! Replay every exact fixture through independent core inputs and the exported C API.
#[cfg(test)]
#[rustfmt::skip]
mod replay {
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
            vec![match self {
                Self::Less => -1,
                Self::Equal => 0,
                Self::Greater => 1,
            }]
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
            if self.len == 0 {
                return Vec::new();
            }
            let mut v = vec![i128::from(self.low)];
            v.extend(
                self.coeffs[..usize::try_from(self.len).unwrap()]
                    .iter()
                    .copied()
                    .map(i128::from),
            );
            v
        }
    }
    fn window(coefficient: impl Fn(i32, i32) -> i64) -> Vec<i128> {
        let mut bounds: Option<(i32, i32, i32, i32)> = None;
        for a in -32..=31 {
            for b in -12..=19 {
                if coefficient(a, b) != 0 {
                    bounds = Some(bounds.map_or((a, a, b, b), |(al, ah, bl, bh)| {
                        (al.min(a), ah.max(a), bl.min(b), bh.max(b))
                    }));
                }
            }
        }
        let Some((al, ah, bl, bh)) = bounds else {
            return Vec::new();
        };
        let mut v = vec![
            al.into(),
            bl.into(),
            (ah - al + 1).into(),
            (bh - bl + 1).into(),
        ];
        for a in al..=ah {
            for b in bl..=bh {
                v.push(coefficient(a, b).into());
            }
        }
        v
    }
    impl Exact for Poly2 {
        fn exact(&self) -> Vec<i128> {
            window(|a, b| self.coefficient(a, b))
        }
    }
    impl Exact for Box<RmKnotsPoly2> {
        fn exact(&self) -> Vec<i128> {
            window(|a, b| {
                self.coeffs[usize::try_from(a + 32).unwrap()][usize::try_from(b + 12).unwrap()]
            })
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
            v.extend(
                self.letters[..usize::try_from(self.len).unwrap()]
                    .iter()
                    .copied()
                    .map(i128::from),
            );
            v
        }
    }
    impl Exact for (u64, u64) {
        fn exact(&self) -> Vec<i128> {
            (u128::from(self.0) + (u128::from(self.1) << 64)).exact()
        }
    }
    fn integers(text: &str) -> Vec<i128> {
        if text == "-" {
            Vec::new()
        } else {
            text.split(';').map(|n| n.parse().unwrap()).collect()
        }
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
        RmKnotsErrorDetail {
            code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
    fn check<O: Exact + Clone + PartialEq>(
        row: &Row<'_>,
        reference: Result<Vec<i128>, Fault>,
        marker: O,
        mut call: impl FnMut(&mut O, *mut RmKnotsErrorDetail) -> i32,
    ) -> (i32, Vec<String>) {
        let mut failures = Vec::new();
        let mut d = RmKnotsErrorDetail {
            code: -99,
            set: 31,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        };
        let mut out = marker.clone();
        let code = call(&mut out, &raw mut d);
        let expected = reference.as_ref().err().map_or_else(|| detail(0), Fault::detail);
        if code != expected.code {
            failures.push(format!("code {code}, expected {}", expected.code));
        }
        // Compare floating fields by bits as well, so success requires all-zero fields.
        if d != expected
            || d.expected_value.to_bits() != expected.expected_value.to_bits()
            || d.found_value.to_bits() != expected.found_value.to_bits()
        {
            failures.push("error detail differs".into());
        }
        if let Ok(value) = reference {
            if row.error != "-" || code != 0 || out.exact() != value || value != row.oracle {
                failures.push("C/core/oracle values differ".into());
            }
        } else {
            let kind = if row.error.starts_with("InvalidInput:") {
                1
            } else if row.error == "NoValue" {
                2
            } else {
                0
            };
            if code & 255 != kind || kind == 0 || out != marker {
                failures.push("error kind or untouched output differs".into());
            }
            let mut fresh = marker;
            if call(&mut fresh, ptr::null_mut()) != code || fresh != out {
                failures.push("null detail retry differs or wrote output".into());
            }
        }
        (code, failures)
    }
    fn replay(row: &Row<'_>) -> (i32, Vec<String>) {
        let laurent = RmKnotsLaurent { low: -99, len: 99, coeffs: [99; 128] };
        let pd = RmKnotsPd { count: 99, crossings: [[99; 4]; 64], signs: [99; 64] };
        let braid = RmKnotsBraid { strands: 99, len: 99, letters: [99; 64] };
        macro_rules! one {
            ($input:expr, $names:expr, $core:expr, $c:ident, $marker:expr $(, $arg:expr)*) => {{
                let (input, built) = $input;
                let core = built.and_then(|p| ($core)(&p).map(|v| v.exact()).map_err(|e| fault_of(&e, $names)));
                check(row, core, $marker, |out, d| {
                    // SAFETY: all pointers are aligned, live, and distinct; output and detail are writable.
                    unsafe { $c(&raw const input, $($arg,)* &raw mut *out, d) }
                })
            }};
        }
        match row.function {
            "component_count" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::diagram::component_count(p)), rm_knots_component_count, 99_usize),
            "writhe" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::diagram::writhe(p)), rm_knots_writhe, 99_i32),
            "linking_number" => {
                let i = usize::try_from(row.ints[0]).unwrap();
                let j = usize::try_from(row.ints[1]).unwrap();
                one!(row.pd(), &["pd", "i", "j"], |p| ricemath_knots::diagram::linking_number(p, i, j), rm_knots_linking_number, 99_i32, i, j)
            }
            "mirror" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::moves::mirror(p)), rm_knots_mirror, pd),
            "seifert_circle_count" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::moves::seifert_circle_count(p)), rm_knots_seifert_circle_count, 99_usize),
            "is_alternating" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::moves::is_alternating(p)), rm_knots_is_alternating, 99_i32),
            "kauffman_bracket" => one!(row.pd(), &["pd"], ricemath_knots::bracket::kauffman_bracket, rm_knots_kauffman_bracket, laurent),
            "jones_polynomial" => one!(row.pd(), &["pd"], ricemath_knots::bracket::jones_polynomial, rm_knots_jones_polynomial, laurent),
            "alexander_polynomial" => one!(row.pd(), &["pd"], ricemath_knots::alexander::alexander_polynomial, rm_knots_alexander_polynomial, laurent),
            "conway_polynomial" => one!(row.pd(), &["pd"], ricemath_knots::alexander::conway_polynomial, rm_knots_conway_polynomial, laurent),
            "knot_determinant" => one!(row.pd(), &["pd"], ricemath_knots::alexander::knot_determinant, rm_knots_knot_determinant, 99_u64),
            "is_tricolorable" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::colorings::is_tricolorable(p)), rm_knots_is_tricolorable, 99_i32),
            "braid_closure" => one!(row.braid(0), &["b"], ricemath_knots::braids::braid_closure, rm_knots_braid_closure, pd),
            "exponent_sum" => one!(row.braid(0), &["b"], |b| Ok(ricemath_knots::braids::exponent_sum(b)), rm_knots_exponent_sum, 99_i32),
            "handle_reduce" => one!(row.braid(0), &["b"], ricemath_knots::dehornoy::handle_reduce, rm_knots_handle_reduce, braid),
            "is_trivial_braid" => one!(row.braid(0), &["b"], ricemath_knots::dehornoy::is_trivial_braid, rm_knots_is_trivial_braid, 99_i32),
            "braids_equal" | "sigma_compare" => {
                let (a, ca) = row.braid(0);
                let (b, cb) = row.braid(1);
                macro_rules! pair {
                    ($core:path, $c:ident) => {{
                        let core = ca.and_then(|a| cb.map(|b| (a, b))).and_then(|(a, b)|
                            $core(&a, &b).map(|v| v.exact()).map_err(|e| fault_of(&e, &["a", "b"])));
                        check(row, core, 99_i32, |out, d| {
                            // SAFETY: inputs, output, and detail have valid, distinct storage.
                            unsafe { $c(&raw const a, &raw const b, &raw mut *out, d) }
                        })
                    }};
                }
                if row.function == "braids_equal" {
                    pair!(ricemath_knots::dehornoy::braids_equal, rm_knots_braids_equal)
                } else { pair!(ricemath_knots::dehornoy::sigma_compare, rm_knots_sigma_compare) }
            }
            "homfly_polynomial" => {
                let (input, built) = row.pd();
                let core = built.and_then(|p| ricemath_knots::homfly::homfly_polynomial(&p)
                    .map(|v| v.exact()).map_err(|e| fault_of(&e, &["pd"])));
                check(row, core, Box::new(RmKnotsPoly2 { coeffs: [[99; 32]; 64] }), |out, d| {
                    // SAFETY: the boxed output, input, and detail are valid and distinct.
                    unsafe { rm_knots_homfly_polynomial(&raw const input, &raw mut **out, d) }
                })
            }
            "fox_coloring_count" => {
                let (input, built) = row.pd();
                let p = u32::try_from(row.ints[0]).unwrap();
                let core = built.and_then(|pd| ricemath_knots::colorings::fox_coloring_count(&pd, p)
                    .map(|v| v.exact()).map_err(|e| fault_of(&e, &["pd", "p"])));
                check(row, core, (99_u64, 101_u64), |out, d| {
                    // SAFETY: both output words, input, and detail are valid and distinct.
                    unsafe { rm_knots_fox_coloring_count(&raw const input, p, &raw mut out.0, &raw mut out.1, d) }
                })
            }
            name => panic!("unknown fixture function {name}"),
        }
    }
    #[test]
    fn replay_exact() {
        let start = Instant::now();
        let mut lines = include_str!("../../tests/fixtures/exact.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).unwrap();
        let mut counts = BTreeMap::new();
        let mut errors = [0; 3];
        let mut no_values = BTreeMap::new();
        let mut failures = Vec::new();
        let mut rows = 0;
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), columns.len());
            let row = Row {
                function: fields[col("function")],
                pd: fields[col("pd")],
                braid: fields[col("braid")],
                ints: integers(fields[col("ints")]),
                error: fields[col("error")],
                oracle: integers(fields[col("o")]),
            };
            let (code, differences) = replay(&row);
            rows += 1;
            *counts.entry(row.function).or_insert(0) += 1;
            if code != 0 {
                errors[usize::try_from(code & 255).unwrap()] += 1;
            }
            if code & 255 == 2 { *no_values.entry(row.function).or_insert(0) += 1; }
            if !differences.is_empty() {
                failures.push(format!(
                    "{} {}: {}",
                    row.function,
                    fields[col("case")],
                    differences.join(", ")
                ));
            }
        }
        println!(
            "{rows} replayed rows, {} error rows ({} InvalidInput, {} NoValue), {} functions, {:.3} seconds",
            errors[1] + errors[2],
            errors[1],
            errors[2],
            counts.len(),
            start.elapsed().as_secs_f64()
        );
        assert!(
            failures.is_empty(),
            "{} failed rows:\n{}",
            failures.len(),
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert_eq!((rows, counts.len(), errors), (1853, 20, [0, 320, 2]));
        assert!(counts.values().all(|n| *n > 0));
        assert_eq!(no_values, BTreeMap::from([("fox_coloring_count", 1), ("handle_reduce", 1)]));
    }
}
