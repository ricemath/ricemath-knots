//! Comparison inputs for moves; results are calculated only by Rust.
use super::{code, error_fields, line, pd_fields};
use ricemath_knots::moves::{
    is_alternating, kink_count, mirror, remove_kinks, seifert_circle_count,
};
use ricemath_knots::{BraidWord, Error, PdCode, braid_closure};

const FUNCTIONS: [&str; 5] = [
    "mirror",
    "seifert_circle_count",
    "is_alternating",
    "kink_count",
    "remove_kinks",
];
// Indices reuse the diagram input pool; only inputs from exact.tsv are stored.
const FIXTURES: &[(&str, usize)] = &[
    ("fixture_0_unknot", 0),
    ("fixture_1_kink_1122", 1),
    ("fixture_2_kink_1221", 2),
    ("fixture_3_kink_2112", 3),
    ("fixture_4_kink_2211", 4),
    ("fixture_5_t2_3", 5),
    ("fixture_6_t2_5", 6),
    ("fixture_7_t2_7", 7),
    ("fixture_8_t2_9", 8),
    ("fixture_9_t2_11", 9),
    ("fixture_10_t2_m3", 10),
    ("fixture_11_t2_m5", 11),
    ("fixture_12_t2_2", 12),
    ("fixture_13_t2_m2", 13),
    ("fixture_14_t2_4", 14),
    ("fixture_15_t2_6", 15),
    ("fixture_16_t3_4", 16),
    ("fixture_17_t3_5", 17),
    ("fixture_18_t3_7", 18),
    ("fixture_19_t4_5", 19),
    ("fixture_20_t3_m4", 20),
    ("fixture_21_t3_3", 21),
    ("fixture_22_alt1", 22),
    ("fixture_23_alt2", 23),
    ("fixture_24_alt3", 24),
    ("fixture_25_alt4", 25),
    ("fixture_26_alt5", 26),
    ("fixture_27_unknot_s1", 4),
    ("fixture_28_unknot_s1m", 2),
    ("fixture_29_unknot_s12", 27),
    ("fixture_30_unknot_s1m2", 22),
    ("fixture_31_unknot_s123", 28),
    ("fixture_32_w6", 29),
    ("fixture_33_w7", 30),
    ("fixture_34_split_t23_t23", 31),
    ("fixture_35_stab_t23", 32),
    ("fixture_36_stab_t23m", 33),
    ("fixture_37_conj_alt2", 34),
    ("fixture_38_chain3", 35),
    ("fixture_39_chain4", 36),
    ("fixture_40_rnd00", 37),
    ("fixture_41_rnd01", 38),
    ("fixture_42_rnd02", 39),
    ("fixture_43_rnd03", 40),
    ("fixture_44_rnd04", 41),
    ("fixture_45_rnd05", 42),
    ("fixture_46_rnd06", 43),
    ("fixture_47_rnd07", 44),
    ("fixture_48_rnd08", 45),
    ("fixture_49_rnd09", 46),
    ("fixture_50_rnd10", 47),
    ("fixture_51_rnd11", 48),
    ("fixture_52_rnd12", 49),
    ("fixture_53_rnd13", 50),
    ("fixture_54_rnd15", 51),
    ("fixture_55_rnd16", 52),
    ("fixture_56_rnd17", 53),
    ("fixture_57_rnd18", 54),
    ("fixture_58_rnd19", 55),
    ("fixture_59_rnd20", 56),
    ("fixture_60_rnd21", 57),
    ("fixture_61_rnd22", 58),
    ("fixture_62_rnd23", 59),
    ("fixture_63_max64", 60),
    ("fixture_64_t2_21", 61),
    ("fixture_65_t2_25", 62),
    ("fixture_66_range", 63),
    ("fixture_67_thrice", 64),
    ("fixture_68_labels", 65),
    ("fixture_69_nonplanar", 66),
    ("fixture_70_ambiguous", 67),
    ("fixture_71_over64", 68),
];

fn emit(out: &mut String, case: &str, crossings: &[[u8; 4]]) {
    for function in FUNCTIONS {
        let value = PdCode::new(crossings).and_then(|pd| match function {
            "mirror" => Ok(pd_fields(&mirror(&pd))),
            "seifert_circle_count" => Ok(seifert_circle_count(&pd).to_string()),
            "is_alternating" => Ok(u8::from(is_alternating(&pd)).to_string()),
            "kink_count" => Ok(kink_count(&pd).to_string()),
            _ => remove_kinks(&pd).map(|(d, circles)| format!("{}\t{circles}", pd_fields(&d))),
        });
        let result = match value {
            Ok(v) => v,
            Err(e) => error_fields(&e),
        };
        line(out, function, case, &code(crossings), &result);
    }
}

pub(super) fn cases(out: &mut String) -> Result<(), Error> {
    for &(case, index) in FIXTURES {
        if let Some(crossings) = super::diagram::CODES.get(index) {
            emit(out, case, crossings);
        }
    }
    let words: [(usize, &[i8]); 6] = [
        (2, &[1]),
        (2, &[1, 1]),
        (2, &[1, 1, 1]),
        (2, &[1, 1, 1, 1]),
        (3, &[1, -2, 1, -2]),
        (4, &[1, 2, 3, 1, 2, 3]),
    ];
    for (i, (n, letters)) in words.iter().enumerate() {
        let pd = braid_closure(&BraidWord::new(*n, letters)?)?;
        emit(out, &format!("rust_word_{i}"), pd.crossings());
        emit(out, &format!("rust_mirror_{i}"), mirror(&pd).crossings());
    }
    for k in 1..=5 {
        for (n, letters, kind) in [
            (2, vec![1; k], "positive"),
            (3, [1, -2].repeat(k), "alternating"),
        ] {
            let pd = braid_closure(&BraidWord::new(n, &letters)?)?;
            emit(out, &format!("rust_{kind}_{k}"), pd.crossings());
        }
    }
    let pd = braid_closure(&BraidWord::new(3, &[1, 2].repeat(4))?)?;
    emit(out, "rust_non_alternating", pd.crossings());
    for n in [1_u8, 2, 24, 25, 63, 64, 65] {
        let crossings: Vec<[u8; 4]> = (1..=n)
            .map(|k| [2 * k - 1, 2 * k, 2 * k, if k == n { 1 } else { 2 * k + 1 }])
            .collect();
        emit(out, &format!("rust_chain_{n}"), &crossings);
    }
    emit(out, "rust_split", &super::TWO_KINKS);
    emit(out, "rust_zero", &[[0, 0, 1, 1]]);
    Ok(())
}
