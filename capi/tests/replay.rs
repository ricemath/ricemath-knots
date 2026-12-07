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
    scalar!(u8, usize, i32, u64, u128, bool);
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
    impl Exact for (RmKnotsPd, usize) {
        fn exact(&self) -> Vec<i128> {
            let mut v = self.0.exact();
            v.extend(self.1.exact());
            v
        }
    }
    /// The C Burau output: strands, then entry length and Laurent words per written entry.
    #[derive(Clone, PartialEq)]
    struct Burau {
        strands: usize,
        entries: Vec<RmKnotsLaurent>,
        written: usize,
    }
    impl Exact for Burau {
        fn exact(&self) -> Vec<i128> {
            let mut v = vec![i128::try_from(self.strands).unwrap()];
            for p in self.entries.iter().take(self.written) {
                v.push(i128::from(p.len));
                v.extend(p.exact());
            }
            v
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
            "arf_invariant" => one!(row.pd(), &["pd"], ricemath_knots::alexander::arf_invariant, rm_knots_arf_invariant, 99_i32),
            "fox_coloring_count_mod" => {
                let (input, built) = row.pd();
                let n = u32::try_from(row.ints[0]).unwrap();
                let core = built.and_then(|pd| ricemath_knots::colorings::fox_coloring_count_mod(&pd, n)
                    .map(|v| v.exact()).map_err(|e| fault_of(&e, &["pd", "n"])));
                check(row, core, (99_u64, 101_u64), |out, d| {
                    // SAFETY: both output words, input, and detail are valid and distinct.
                    unsafe { rm_knots_fox_coloring_count_mod(&raw const input, n, &raw mut out.0, &raw mut out.1, d) }
                })
            }
            "all_a_state_circles" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::bracket::all_a_state_circles(p)), rm_knots_all_a_state_circles, 99_usize),
            "all_b_state_circles" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::bracket::all_b_state_circles(p)), rm_knots_all_b_state_circles, 99_usize),
            "is_plus_adequate" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::bracket::is_plus_adequate(p)), rm_knots_is_plus_adequate, 99_i32),
            "is_minus_adequate" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::bracket::is_minus_adequate(p)), rm_knots_is_minus_adequate, 99_i32),
            "braid_index_lower_bound" => one!(row.pd(), &["pd"], ricemath_knots::homfly::braid_index_lower_bound, rm_knots_braid_index_lower_bound, 99_usize),
            "kink_count" => one!(row.pd(), &["pd"], |p| Ok(ricemath_knots::moves::kink_count(p)), rm_knots_kink_count, 99_usize),
            _ => replay_outputs(row),
        }
    }
    /// Replay the functions with a non-scalar C output or an extra argument.
    fn replay_outputs(row: &Row<'_>) -> (i32, Vec<String>) {
        let laurent = RmKnotsLaurent { low: -99, len: 99, coeffs: [99; 128] };
        let pd = RmKnotsPd { count: 99, crossings: [[99; 4]; 64], signs: [99; 64] };
        match row.function {
            "is_fox_colorable" => {
                let (input, built) = row.pd();
                let n = u32::try_from(row.ints[0]).unwrap();
                let core = built.and_then(|pd| ricemath_knots::colorings::is_fox_colorable(&pd, n)
                    .map(|v| v.exact()).map_err(|e| fault_of(&e, &["pd", "n"])));
                check(row, core, 99_i32, |out, d| {
                    // SAFETY: input, output, and detail are valid and distinct.
                    unsafe { rm_knots_is_fox_colorable(&raw const input, n, &raw mut *out, d) }
                })
            }
            "remove_kinks" => {
                let (input, built) = row.pd();
                let core = built.and_then(|p| ricemath_knots::moves::remove_kinks(&p)
                    .map(|(r, circles)| { let mut v = r.exact(); v.extend(circles.exact()); v })
                    .map_err(|e| fault_of(&e, &["pd"])));
                check(row, core, (pd, 99_usize), |out, d| {
                    // SAFETY: input, both outputs, and detail are valid and distinct.
                    unsafe { rm_knots_remove_kinks(&raw const input, &raw mut out.0, &raw mut out.1, d) }
                })
            }
            "burau_matrix" => {
                let (input, built) = row.braid(0);
                let core = built.and_then(|b| {
                    let n = b.strands();
                    let mut m = vec![LaurentPoly::zero(); n * n];
                    let size = ricemath_knots::dehornoy::burau_matrix(&b, &mut m).map_err(|e| fault_of(&e, &["b", "out"]))?;
                    let mut v = vec![i128::try_from(n).unwrap()];
                    for p in m.iter().take(size) {
                        v.push(i128::try_from(p.coefficients().len()).unwrap());
                        v.extend(p.exact());
                    }
                    Ok(v)
                });
                let marker = Burau { strands: usize::try_from(input.strands).unwrap(), entries: vec![laurent; 256], written: 99 };
                let mut workspace = vec![0_u64; 33280];
                check(row, core, marker, |out, d| {
                    // SAFETY: the workspace holds 33280 words, out holds 256 entries; all are distinct.
                    unsafe { rm_knots_burau_matrix(&raw const input, workspace.as_mut_ptr(), out.entries.len(),
                        out.entries.as_mut_ptr(), &raw mut out.written, d) }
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
    fn fixture(function: &str, case: &str) -> Row<'static> {
        let mut lines = include_str!("../../tests/fixtures/exact.tsv").lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).unwrap();
        let fields: Vec<_> = lines.map(|l| l.split('\t').collect::<Vec<_>>())
            .find(|f| f[col("function")] == function && f[col("case")] == case).unwrap();
        Row { function: fields[col("function")], pd: fields[col("pd")], braid: fields[col("braid")],
            ints: integers(fields[col("ints")]), error: fields[col("error")], oracle: integers(fields[col("o")]) }
    }
    fn probe<O: Clone + PartialEq + core::fmt::Debug>(
        marker: O, expected: RmKnotsErrorDetail,
        call: impl FnOnce(&mut O, *mut RmKnotsErrorDetail) -> i32,
    ) {
        let mut out = marker;
        let unchanged = out.clone();
        let mut d = RmKnotsErrorDetail { code: -99, set: 31, expected: 1, found: 2, index: 3,
            expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] };
        assert_eq!(call(&mut out, &raw mut d), expected.code);
        assert_eq!(d, expected);
        assert_eq!(d.expected_value.to_bits(), expected.expected_value.to_bits());
        assert_eq!(d.found_value.to_bits(), expected.found_value.to_bits());
        assert_eq!(out, unchanged);
    }
    fn null_detail(position: usize, field: &str) -> RmKnotsErrorDetail {
        let mut d = detail(3 + 256 * i32::try_from(position + 1).unwrap());
        for (dst, src) in d.field.iter_mut().zip(field.bytes()) { *dst = core::ffi::c_char::from_ne_bytes([src]); }
        for (dst, src) in d.reason.iter_mut().zip(b"the pointer is null") { *dst = core::ffi::c_char::from_ne_bytes([*src]); }
        d
    }
    fn input_cases<I, O: Clone + PartialEq + core::fmt::Debug>(
        input: &I, bad: &[(I, ricemath_knots::Error)], marker: O, names: &[&str], position: usize,
        call: impl Fn(*const I, *mut O, *mut RmKnotsErrorDetail) -> i32,
    ) -> usize {
        for (value, e) in bad {
            let expected = fault_at(e, position).detail();
            assert_eq!(expected.code, 1 + 256 * i32::try_from(position + 1).unwrap());
            assert_eq!(expected.code, error_code(e, &[]) + 256 * i32::try_from(position + 1).unwrap());
            probe(marker.clone(), expected, |out, d| call(value, out, d));
        }
        probe(marker.clone(), null_detail(position, names[position]), |out, d| call(ptr::null(), out, d));
        probe(marker, null_detail(names.len(), "out"), |_, d| call(input, ptr::null_mut(), d));
        bad.len() + 2
    }
    #[test]
    fn input_checks() {
        let start = Instant::now();
        let t = [[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]];
        let pd = pd_of(&PdCode::new(&t).unwrap());
        let mut bad_pd = Vec::new();
        let mut zero = t; zero[0][0] = 0;
        let mut high = t; high[0][2] = 7;
        let mut triple = t; triple[0][0] = 2;
        for crossings in [vec![[1, 1, 2, 2]; 65], zero.to_vec(), high.to_vec(), triple.to_vec()] {
            let mut raw = pd; raw.count = crossings.len().try_into().unwrap();
            for (dst, src) in raw.crossings.iter_mut().zip(&crossings) { *dst = *src; }
            bad_pd.push((raw, PdCode::new(&crossings).unwrap_err()));
        }
        let (raw, error) = fixture("component_count", "nonplanar").pd();
        bad_pd.push((raw, PdCode::new(&raw.crossings[..usize::try_from(raw.count).unwrap()]).unwrap_err()));
        assert_eq!(error.unwrap_err().detail(), fault_at(&bad_pd[4].1, 0).detail());
        let braid = braid_of(&BraidWord::new(2, &[1, 1, 1]).unwrap());
        let bad_braid: Vec<_> = [(0, vec![]), (1, vec![]), (17, vec![]), (2, vec![0]), (2, vec![2]), (2, vec![1; 65])]
            .into_iter().map(|(n, letters)| {
                let mut raw = braid; raw.strands = n; raw.len = letters.len().try_into().unwrap();
                for (dst, src) in raw.letters.iter_mut().zip(&letters) { *dst = *src; }
                (raw, BraidWord::new(usize::try_from(n).unwrap(), &letters).unwrap_err())
            }).collect();
        let mut checks = 0;
        macro_rules! one {
            ($f:ident, $input:expr, $bad:expr, $marker:expr, $names:expr $(, $arg:expr)*) => {
                checks += input_cases($input, $bad, $marker, $names, 0, |input, out, d| {
                    // SAFETY: pointers are null or live, aligned, distinct values; outputs and detail are writable.
                    unsafe { $f(input, $($arg,)* out, d) }
                });
            };
        }
        macro_rules! pd_case {
            ($f:ident, $marker:expr) => { one!($f, &pd, &bad_pd, $marker, &["pd"]); };
        }
        pd_case!(rm_knots_component_count, 99_usize);
        pd_case!(rm_knots_writhe, 99_i32);
        one!(rm_knots_linking_number, &pd, &bad_pd, 99_i32, &["pd", "i", "j"], 0, 1);
        pd_case!(rm_knots_mirror, pd);
        pd_case!(rm_knots_seifert_circle_count, 99_usize);
        pd_case!(rm_knots_is_alternating, 99_i32);
        let laurent = RmKnotsLaurent { low: -99, len: 99, coeffs: [99; 128] };
        pd_case!(rm_knots_kauffman_bracket, laurent);
        pd_case!(rm_knots_jones_polynomial, laurent);
        pd_case!(rm_knots_alexander_polynomial, laurent);
        pd_case!(rm_knots_conway_polynomial, laurent);
        pd_case!(rm_knots_knot_determinant, 99_u64);
        pd_case!(rm_knots_is_tricolorable, 99_i32);
        pd_case!(rm_knots_homfly_polynomial, RmKnotsPoly2 { coeffs: [[99; 32]; 64] });
        one!(rm_knots_braid_closure, &braid, &bad_braid, pd, &["b"]);
        one!(rm_knots_exponent_sum, &braid, &bad_braid, 99_i32, &["b"]);
        one!(rm_knots_handle_reduce, &braid, &bad_braid, braid, &["b"]);
        one!(rm_knots_is_trivial_braid, &braid, &bad_braid, 99_i32, &["b"]);
        for function in [rm_knots_braids_equal, rm_knots_sigma_compare] {
            for position in 0..2 {
                checks += input_cases(&braid, &bad_braid, 99_i32, &["a", "b"], position, |input, out, d| {
                    let (a, b) = if position == 0 { (input, &raw const braid) } else { (&raw const braid, input) };
                    // SAFETY: pointers are null or live, aligned, distinct values with writable output and detail.
                    unsafe { function(a, b, out, d) }
                });
            }
        }
        for (i, j, code) in [(1, 0, 513), (0, 1, 769)] {
            let e = ricemath_knots::linking_number(&pd_code(&pd).unwrap(), i, j).unwrap_err();
            assert_eq!(error_code(&e, &["pd", "i", "j"]), code);
            probe(99_i32, fault_of(&e, &["pd", "i", "j"]).detail(), |out, d| {
                // SAFETY: input, output, and detail are live, aligned and distinct.
                unsafe { rm_knots_linking_number(&raw const pd, i, j, out, d) }
            });
            checks += 1;
        }
        checks += fox_checks(&pd, &bad_pd);
        assert_eq!(checks, 170);
        println!("{checks} input checks, {:.3} seconds", start.elapsed().as_secs_f64());
    }
    fn fox_checks(pd: &RmKnotsPd, bad: &[(RmKnotsPd, ricemath_knots::Error)]) -> usize {
        let mut cases: Vec<_> = bad.iter().map(|(raw, e)| {
            let expected = fault_at(e, 0).detail();
            assert_eq!(expected.code, 257);
            assert_eq!(expected.code, error_code(e, &["crossings"]));
            (*raw, 3, expected, None)
        }).collect();
        for p in [0, 1, 4, u32::MAX] {
            let e = ricemath_knots::fox_coloring_count(&pd_code(pd).unwrap(), p).unwrap_err();
            assert_eq!(error_code(&e, &["pd", "p"]), 513);
            cases.push((*pd, p, fault_of(&e, &["pd", "p"]).detail(), None));
        }
        let row = fixture("fox_coloring_count", "hopf9_big_p");
        let (raw, built) = row.pd();
        let p = u32::try_from(row.ints[0]).unwrap();
        let e = ricemath_knots::fox_coloring_count(&built.unwrap(), p).unwrap_err();
        assert_eq!(error_code(&e, &["pd", "p"]), 2);
        cases.push((raw, p, fault_of(&e, &["pd", "p"]).detail(), None));
        for (position, name) in [(0, "pd"), (2, "out_lo"), (3, "out_hi")] {
            cases.push((*pd, 3, null_detail(position, name), Some(position)));
        }
        for (raw, p, expected, null) in &cases {
            probe((99_u64, 101_u64), *expected, |out, d| {
                let input = if *null == Some(0) { ptr::null() } else { &raw const *raw };
                let lo = if *null == Some(2) { ptr::null_mut() } else { &raw mut out.0 };
                let hi = if *null == Some(3) { ptr::null_mut() } else { &raw mut out.1 };
                // SAFETY: pointers are null or live, aligned and distinct; outputs and detail are writable.
                unsafe { rm_knots_fox_coloring_count(input, *p, lo, hi, d) }
            });
        }
        cases.len()
    }

    /// Functions of `fresh_points.tsv` whose input is a diagram: the replay gives them the braid closure.
    const BRAID_INPUT: [&str; 7] = ["braid_closure", "exponent_sum", "handle_reduce", "is_trivial_braid",
        "braids_equal", "sigma_compare", "burau_matrix"];
    #[test]
    fn replay_fresh() {
        let start = Instant::now();
        let mut lines = include_str!("../../tests/sverif/generated/fresh_points.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).unwrap();
        let mut counts = BTreeMap::new();
        let mut failures = Vec::new();
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), columns.len());
            let function = fields[col("function")];
            let braid = fields[col("braid")];
            let pd = if BRAID_INPUT.contains(&function) { "-".to_string() } else {
                let (n, letters) = braid.split_once(':').unwrap();
                let letters: Vec<i8> = letters.split(',').filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect();
                let b = BraidWord::new(n.parse().unwrap(), &letters).unwrap();
                let closure = ricemath_knots::braids::braid_closure(&b).unwrap();
                closure.crossings().iter().map(|c| c.iter().map(u8::to_string).collect::<Vec<_>>().join(","))
                    .collect::<Vec<_>>().join(";")
            };
            let row = Row { function, pd: &pd, braid, ints: integers(fields[col("ints")]), error: "-",
                oracle: integers(fields[col("o")]) };
            let (code, differences) = replay(&row);
            *counts.entry(function).or_insert(0) += 1;
            if code != 0 || !differences.is_empty() {
                failures.push(format!("{function} {braid}: code {code}, {}", differences.join(", ")));
            }
        }
        println!("{} fresh rows, {} functions, {:.3} seconds", counts.values().sum::<usize>(), counts.len(),
            start.elapsed().as_secs_f64());
        assert!(failures.is_empty(), "{} failed fresh rows:\n{}", failures.len(), failures[..failures.len().min(20)].join("\n"));
        // Every function of the fresh file has a C entry point, so all of them are replayed.
        assert_eq!(counts.len(), 31);
        assert!(counts.contains_key("arf_invariant") && counts.contains_key("fox_coloring_count_mod"));
    }
    /// Error rows of the 11 functions that `tests/fixtures/exact.tsv` does not hold: refused inputs
    /// give the core error detail, and the output stays untouched.
    #[test]
    fn errors_of_functions_outside_exact() {
        let t = [[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]];
        let pd = pd_of(&PdCode::new(&t).unwrap());
        let mut bad_pd = Vec::new();
        let mut zero = t; zero[0][0] = 0;
        let mut high = t; high[0][2] = 7;
        for crossings in [vec![[1, 1, 2, 2]; 65], zero.to_vec(), high.to_vec()] {
            let mut raw = pd; raw.count = crossings.len().try_into().unwrap();
            for (dst, src) in raw.crossings.iter_mut().zip(&crossings) { *dst = *src; }
            bad_pd.push((raw, fault_at(&PdCode::new(&crossings).unwrap_err(), 0).detail()));
        }
        let mut checks = BTreeMap::new();
        macro_rules! bad {
            ($name:literal, $marker:expr, |$input:ident, $out:ident, $d:ident| $call:expr) => {
                for (raw, expected) in &bad_pd {
                    probe($marker, *expected, |$out, $d| {
                        let $input = &raw const *raw;
                        // SAFETY: the input, output and detail are live, aligned and distinct.
                        unsafe { $call }
                    });
                    *checks.entry($name).or_insert(0) += 1;
                }
            };
        }
        bad!("arf_invariant", 99_i32, |p, out, d| rm_knots_arf_invariant(p, out, d));
        bad!("all_a_state_circles", 99_usize, |p, out, d| rm_knots_all_a_state_circles(p, out, d));
        bad!("all_b_state_circles", 99_usize, |p, out, d| rm_knots_all_b_state_circles(p, out, d));
        bad!("is_plus_adequate", 99_i32, |p, out, d| rm_knots_is_plus_adequate(p, out, d));
        bad!("is_minus_adequate", 99_i32, |p, out, d| rm_knots_is_minus_adequate(p, out, d));
        bad!("fox_coloring_count_mod", (99_u64, 101_u64), |p, out, d| rm_knots_fox_coloring_count_mod(p, 3, &raw mut out.0, &raw mut out.1, d));
        bad!("is_fox_colorable", 99_i32, |p, out, d| rm_knots_is_fox_colorable(p, 3, out, d));
        bad!("braid_index_lower_bound", 99_usize, |p, out, d| rm_knots_braid_index_lower_bound(p, out, d));
        bad!("kink_count", 99_usize, |p, out, d| rm_knots_kink_count(p, out, d));
        let marker_pd = RmKnotsPd { count: 99, crossings: [[99; 4]; 64], signs: [99; 64] };
        bad!("remove_kinks", (marker_pd, 99_usize), |p, out, d| rm_knots_remove_kinks(p, &raw mut out.0, &raw mut out.1, d));
        // Refused arguments of the two functions with a modulus: the core error, output untouched.
        let trefoil = PdCode::new(&t).unwrap();
        for n in [0, 1] {
            let e = ricemath_knots::colorings::fox_coloring_count_mod(&trefoil, n).unwrap_err();
            probe((99_u64, 101_u64), fault_of(&e, &["pd", "n"]).detail(), |out, d| {
                // SAFETY: input, outputs, and detail are live, aligned and distinct.
                unsafe { rm_knots_fox_coloring_count_mod(&raw const pd, n, &raw mut out.0, &raw mut out.1, d) }
            });
            let e = ricemath_knots::colorings::is_fox_colorable(&trefoil, n).unwrap_err();
            probe(99_i32, fault_of(&e, &["pd", "n"]).detail(), |out, d| {
                // SAFETY: input, output, and detail are live, aligned and distinct.
                unsafe { rm_knots_is_fox_colorable(&raw const pd, n, out, d) }
            });
        }
        // burau_matrix refuses a bad braid with the core error detail and writes no matrix.
        let good = braid_of(&BraidWord::new(2, &[1, 1, 1]).unwrap());
        for (n, letters) in [(2_usize, vec![0_i8]), (2, vec![2]), (2, vec![1; 65])] {
            let mut raw = good; raw.strands = n.try_into().unwrap(); raw.len = letters.len().try_into().unwrap();
            for (dst, src) in raw.letters.iter_mut().zip(&letters) { *dst = *src; }
            let expected = fault_at(&BraidWord::new(n, &letters).unwrap_err(), 0).detail();
            let mut workspace = vec![0_u64; 1 << 16];
            let mut matrix = vec![RmKnotsLaurent { low: -99, len: 99, coeffs: [99; 128] }; 4];
            probe(99_usize, expected, |written, d| {
                // SAFETY: input, workspace, matrix, count, and detail are live, aligned and distinct.
                unsafe { rm_knots_burau_matrix(&raw const raw, workspace.as_mut_ptr(), workspace.len(),
                    matrix.as_mut_ptr(), written, d) }
            });
            assert!(matrix.iter().all(|m| m.low == -99 && m.len == 99));
            *checks.entry("burau_matrix").or_insert(0) += 1;
        }
        assert_eq!(checks.len(), 11, "{checks:?}");
    }
}
