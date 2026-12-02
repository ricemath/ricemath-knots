//! Deterministic concurrent C fixture replay with caller-owned outputs and error details.
#[cfg(test)]
#[rustfmt::skip]
mod threads {
    use core::ptr;
    use ricemath_knots_capi::*;
    use std::{sync::Barrier, thread};

    struct Row<'a> {
        function: &'a str,
        case: &'a str,
        pd: RmKnotsPd,
        braids: Vec<RmKnotsBraid>,
        p: u32,
        error: &'a str,
    }
    fn rows() -> Vec<Row<'static>> {
        let mut lines = include_str!("../../tests/fixtures/exact.tsv").lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).unwrap();
        lines.filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            let function = fields[col("function")];
            if !["jones_polynomial", "alexander_polynomial", "fox_coloring_count", "braids_equal", "handle_reduce"].contains(&function) {
                return None;
            }
            let crossings: Vec<[u8; 4]> = if fields[col("pd")] == "-" { Vec::new() } else {
                fields[col("pd")].split(';').map(|c| c.split(',').map(|n| n.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap()).collect()
            };
            let mut pd = RmKnotsPd { count: crossings.len().try_into().unwrap(), crossings: [[0; 4]; 64], signs: [0; 64] };
            for (dst, src) in pd.crossings.iter_mut().zip(crossings) { *dst = src; }
            let braids = fields[col("braid")].split('|').filter(|s| *s != "-").map(|s| {
                let (n, letters) = s.split_once(':').unwrap();
                let letters: Vec<i8> = letters.split(',').filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect();
                let mut b = RmKnotsBraid { strands: n.parse().unwrap(), len: letters.len().try_into().unwrap(), letters: [0; 64] };
                for (dst, src) in b.letters.iter_mut().zip(letters) { *dst = src; }
                b
            }).collect();
            Some(Row { function, case: fields[col("case")], pd, braids,
                p: if function == "fox_coloring_count" { fields[col("ints")].parse().unwrap() } else { 0 },
                error: fields[col("error")] })
        }).collect()
    }
    #[derive(Debug, PartialEq)]
    struct Answer {
        code: i32,
        result: Vec<i128>,
        detail: RmKnotsErrorDetail,
    }
    fn call(row: &Row<'_>) -> Answer {
        let mut d = RmKnotsErrorDetail { code: -99, set: 31, expected: 1, found: 2, index: 3,
            expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] };
        let mut polynomial = RmKnotsLaurent { low: -99, len: 99, coeffs: [99; 128] };
        let mut braid = RmKnotsBraid { strands: 99, len: 99, letters: [99; 64] };
        let (mut lo, mut hi, mut equal) = (99_u64, 101_u64, 99_i32);
        macro_rules! invoke {
            ($f:ident($($arg:expr),*)) => {{
                // SAFETY: all pointers refer to live, aligned, distinct input, output and detail values.
                unsafe { $f($($arg,)* &raw mut d) }
            }};
        }
        let code = match row.function {
            "jones_polynomial" => invoke!(rm_knots_jones_polynomial(&raw const row.pd, &raw mut polynomial)),
            "alexander_polynomial" => invoke!(rm_knots_alexander_polynomial(&raw const row.pd, &raw mut polynomial)),
            "fox_coloring_count" => invoke!(rm_knots_fox_coloring_count(&raw const row.pd, row.p, &raw mut lo, &raw mut hi)),
            "braids_equal" => invoke!(rm_knots_braids_equal(&raw const row.braids[0], &raw const row.braids[1], &raw mut equal)),
            "handle_reduce" => invoke!(rm_knots_handle_reduce(&raw const row.braids[0], &raw mut braid)),
            _ => panic!("unexpected function {}", row.function),
        };
        let result = match row.function {
            "jones_polynomial" | "alexander_polynomial" => {
                let mut result = if polynomial.len == 0 { Vec::new() } else { vec![i128::from(polynomial.low)] };
                result.extend(polynomial.coeffs[..usize::try_from(polynomial.len).unwrap()].iter().copied().map(i128::from));
                result
            }
            "fox_coloring_count" => vec![i128::try_from(u128::from(lo) | (u128::from(hi) << 64)).unwrap()],
            "braids_equal" => vec![i128::from(equal)],
            "handle_reduce" => {
                let mut result = vec![i128::from(braid.strands)];
                result.extend(braid.letters[..usize::try_from(braid.len.min(64)).unwrap()].iter().copied().map(i128::from));
                result
            }
            _ => panic!("unexpected function {}", row.function),
        };
        Answer { code, result, detail: d }
    }
    #[test]
    fn concurrent_replay() {
        let rows = rows();
        let expected: Vec<_> = rows.iter().map(call).collect();
        let mut errors = [0; 3];
        for (row, answer) in rows.iter().zip(&expected) {
            let kind = if row.error.starts_with("InvalidInput:") { 1 } else if row.error == "NoValue" { 2 } else { 0 };
            assert_eq!(answer.code & 255, kind, "{} {}", row.function, row.case);
            errors[usize::try_from(kind).unwrap()] += 1;
            assert_eq!(answer.detail.code, answer.code);
            if kind == 0 {
                let mut zero = answer.detail;
                zero.code = 0; zero.set = 0; zero.expected = 0; zero.found = 0; zero.index = 0;
                zero.expected_value = 0.0; zero.found_value = 0.0; zero.field = [0; 32]; zero.reason = [0; 128];
                assert_eq!(answer.detail, zero);
            }
            assert_eq!(answer.detail.expected_value.to_bits(), 0);
            assert_eq!(answer.detail.found_value.to_bits(), 0);
        }
        assert!(errors[1] > 0 && errors[2] == 2);
        let version = rm_knots_version().addr();
        let names: Vec<_> = (0..=6).map(|k| rm_knots_error_kind_name(k).addr()).collect();
        assert_ne!(version, ptr::null::<u8>().addr());
        let barrier = Barrier::new(4);
        thread::scope(|scope| {
            for worker in 0..4 {
                let (rows, expected, names, barrier) = (&rows, &expected, &names, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    for round in 0..3 {
                        assert_eq!(rm_knots_version().addr(), version);
                        for (kind, name) in (0..=6).zip(names) { assert_eq!(rm_knots_error_kind_name(kind).addr(), *name); }
                        for offset in 0..rows.len() {
                            let index = (worker * rows.len() / 4 + offset) % rows.len();
                            let actual = call(&rows[index]);
                            assert_eq!(actual, expected[index], "worker {worker}, round {round}, {} {}", rows[index].function, rows[index].case);
                            assert_eq!(actual.detail.expected_value.to_bits(), expected[index].detail.expected_value.to_bits());
                            assert_eq!(actual.detail.found_value.to_bits(), expected[index].detail.found_value.to_bits());
                        }
                    }
                });
            }
        });
        println!("{} rows, {} InvalidInput and {} NoValue; {} threaded comparisons", rows.len(), errors[1], errors[2], rows.len() * 12);
    }
}
