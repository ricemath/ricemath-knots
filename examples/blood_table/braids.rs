//! Braid inputs copied mechanically from exact.tsv; all answers are computed by Rust.
use super::{error_fields, line, list, pd_result};
use ricemath_knots::{BraidWord, Error, braid_closure, exponent_sum};

fn word_fields(b: &BraidWord) -> String {
    format!("Ok\t{}\t{}", b.strands(), list(b.letters()))
}

fn record(out: &mut String, function: &str, case: &str, n: usize, letters: &[i8]) {
    let input = format!("{n}\t{}", list(letters));
    let result = BraidWord::new(n, letters).and_then(|b| match function {
        "BraidWord.new" => Ok(word_fields(&b)),
        "BraidWord.strands" => Ok(b.strands().to_string()),
        "BraidWord.letters" => Ok(list(b.letters())),
        "BraidWord.len" => Ok(b.len().to_string()),
        "BraidWord.is_empty" => Ok(u8::from(b.is_empty()).to_string()),
        "BraidWord.inverse" => Ok(word_fields(&b.inverse())),
        "braid_closure" => Ok(pd_result(&braid_closure(&b))),
        "exponent_sum" => Ok(exponent_sum(&b).to_string()),
        _ => Err(Error::InvalidInput {
            name: "function",
            reason: "unknown table function",
        }),
    });
    let text = result.unwrap_or_else(|e| error_fields(&e));
    line(out, function, case, &input, &text);
}

// Function, case, strands, letters: fixture inputs only, never oracle answers.
const FIXTURE_INPUTS: &[(&str, &str, usize, &[i8])] = &[
    ("braid_closure", "fixture_t2_3", 2, &[1, 1, 1]),
    ("exponent_sum", "fixture_t2_3", 2, &[1, 1, 1]),
    ("braid_closure", "fixture_t2_5", 2, &[1, 1, 1, 1, 1]),
    ("exponent_sum", "fixture_t2_5", 2, &[1, 1, 1, 1, 1]),
    ("braid_closure", "fixture_t2_7", 2, &[1, 1, 1, 1, 1, 1, 1]),
    ("exponent_sum", "fixture_t2_7", 2, &[1, 1, 1, 1, 1, 1, 1]),
    (
        "braid_closure",
        "fixture_t2_9",
        2,
        &[1, 1, 1, 1, 1, 1, 1, 1, 1],
    ),
    (
        "exponent_sum",
        "fixture_t2_9",
        2,
        &[1, 1, 1, 1, 1, 1, 1, 1, 1],
    ),
    (
        "braid_closure",
        "fixture_t2_11",
        2,
        &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    ),
    (
        "exponent_sum",
        "fixture_t2_11",
        2,
        &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    ),
    ("braid_closure", "fixture_t2_m3", 2, &[-1, -1, -1]),
    ("exponent_sum", "fixture_t2_m3", 2, &[-1, -1, -1]),
    ("braid_closure", "fixture_t2_m5", 2, &[-1, -1, -1, -1, -1]),
    ("exponent_sum", "fixture_t2_m5", 2, &[-1, -1, -1, -1, -1]),
    ("braid_closure", "fixture_t2_2", 2, &[1, 1]),
    ("exponent_sum", "fixture_t2_2", 2, &[1, 1]),
    ("braid_closure", "fixture_t2_m2", 2, &[-1, -1]),
    ("exponent_sum", "fixture_t2_m2", 2, &[-1, -1]),
    ("braid_closure", "fixture_t2_4", 2, &[1, 1, 1, 1]),
    ("exponent_sum", "fixture_t2_4", 2, &[1, 1, 1, 1]),
    ("braid_closure", "fixture_t2_6", 2, &[1, 1, 1, 1, 1, 1]),
    ("exponent_sum", "fixture_t2_6", 2, &[1, 1, 1, 1, 1, 1]),
    (
        "braid_closure",
        "fixture_t3_4",
        3,
        &[1, 2, 1, 2, 1, 2, 1, 2],
    ),
    ("exponent_sum", "fixture_t3_4", 3, &[1, 2, 1, 2, 1, 2, 1, 2]),
    (
        "braid_closure",
        "fixture_t3_5",
        3,
        &[1, 2, 1, 2, 1, 2, 1, 2, 1, 2],
    ),
    (
        "exponent_sum",
        "fixture_t3_5",
        3,
        &[1, 2, 1, 2, 1, 2, 1, 2, 1, 2],
    ),
    (
        "braid_closure",
        "fixture_t3_7",
        3,
        &[1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2],
    ),
    (
        "exponent_sum",
        "fixture_t3_7",
        3,
        &[1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2],
    ),
    (
        "braid_closure",
        "fixture_t4_5",
        4,
        &[1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3],
    ),
    (
        "exponent_sum",
        "fixture_t4_5",
        4,
        &[1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3],
    ),
    (
        "braid_closure",
        "fixture_t3_m4",
        3,
        &[-1, -2, -1, -2, -1, -2, -1, -2],
    ),
    (
        "exponent_sum",
        "fixture_t3_m4",
        3,
        &[-1, -2, -1, -2, -1, -2, -1, -2],
    ),
    ("braid_closure", "fixture_t3_3", 3, &[1, 2, 1, 2, 1, 2]),
    ("exponent_sum", "fixture_t3_3", 3, &[1, 2, 1, 2, 1, 2]),
    ("braid_closure", "fixture_alt1", 3, &[1, -2]),
    ("exponent_sum", "fixture_alt1", 3, &[1, -2]),
    ("braid_closure", "fixture_alt2", 3, &[1, -2, 1, -2]),
    ("exponent_sum", "fixture_alt2", 3, &[1, -2, 1, -2]),
    ("braid_closure", "fixture_alt3", 3, &[1, -2, 1, -2, 1, -2]),
    ("exponent_sum", "fixture_alt3", 3, &[1, -2, 1, -2, 1, -2]),
    (
        "braid_closure",
        "fixture_alt4",
        3,
        &[1, -2, 1, -2, 1, -2, 1, -2],
    ),
    (
        "exponent_sum",
        "fixture_alt4",
        3,
        &[1, -2, 1, -2, 1, -2, 1, -2],
    ),
    (
        "braid_closure",
        "fixture_alt5",
        3,
        &[1, -2, 1, -2, 1, -2, 1, -2, 1, -2],
    ),
    (
        "exponent_sum",
        "fixture_alt5",
        3,
        &[1, -2, 1, -2, 1, -2, 1, -2, 1, -2],
    ),
    ("braid_closure", "fixture_unknot_s1", 2, &[1]),
    ("exponent_sum", "fixture_unknot_s1", 2, &[1]),
    ("braid_closure", "fixture_unknot_s1m", 2, &[-1]),
    ("exponent_sum", "fixture_unknot_s1m", 2, &[-1]),
    ("braid_closure", "fixture_unknot_s12", 3, &[1, 2]),
    ("exponent_sum", "fixture_unknot_s12", 3, &[1, 2]),
    ("braid_closure", "fixture_unknot_s1m2", 3, &[1, -2]),
    ("exponent_sum", "fixture_unknot_s1m2", 3, &[1, -2]),
    ("braid_closure", "fixture_unknot_s123", 4, &[1, 2, 3]),
    ("exponent_sum", "fixture_unknot_s123", 4, &[1, 2, 3]),
    ("braid_closure", "fixture_w6", 3, &[1, 1, 1, 2, -1, 2]),
    ("exponent_sum", "fixture_w6", 3, &[1, 1, 1, 2, -1, 2]),
    ("braid_closure", "fixture_w7", 3, &[1, 1, 1, 1, 1, 2, -1, 2]),
    ("exponent_sum", "fixture_w7", 3, &[1, 1, 1, 1, 1, 2, -1, 2]),
    (
        "braid_closure",
        "fixture_split_t23_t23",
        4,
        &[1, 1, 1, 3, 3, 3],
    ),
    (
        "exponent_sum",
        "fixture_split_t23_t23",
        4,
        &[1, 1, 1, 3, 3, 3],
    ),
    ("braid_closure", "fixture_stab_t23", 3, &[1, 1, 1, 2]),
    ("exponent_sum", "fixture_stab_t23", 3, &[1, 1, 1, 2]),
    ("braid_closure", "fixture_stab_t23m", 3, &[1, 1, 1, -2]),
    ("exponent_sum", "fixture_stab_t23m", 3, &[1, 1, 1, -2]),
    ("braid_closure", "fixture_conj_alt2", 3, &[-2, 1, -2, 1]),
    ("exponent_sum", "fixture_conj_alt2", 3, &[-2, 1, -2, 1]),
    ("braid_closure", "fixture_chain3", 3, &[1, 1, 2, 2]),
    ("exponent_sum", "fixture_chain3", 3, &[1, 1, 2, 2]),
    ("braid_closure", "fixture_chain4", 4, &[1, 1, 2, 2, 3, 3]),
    ("exponent_sum", "fixture_chain4", 4, &[1, 1, 2, 2, 3, 3]),
    ("braid_closure", "fixture_rnd00", 3, &[-1, 2, 2, -2, -1, -2]),
    ("exponent_sum", "fixture_rnd00", 3, &[-1, 2, 2, -2, -1, -2]),
    (
        "braid_closure",
        "fixture_rnd01",
        4,
        &[3, -2, 2, 2, -1, -2, 1, -3, -3, -1, 3],
    ),
    (
        "exponent_sum",
        "fixture_rnd01",
        4,
        &[3, -2, 2, 2, -1, -2, 1, -3, -3, -1, 3],
    ),
    (
        "braid_closure",
        "fixture_rnd02",
        5,
        &[3, -4, 2, -4, 2, -1, 3],
    ),
    (
        "exponent_sum",
        "fixture_rnd02",
        5,
        &[3, -4, 2, -4, 2, -1, 3],
    ),
    (
        "braid_closure",
        "fixture_rnd03",
        3,
        &[2, 2, -1, -1, -2, 2, 2, 1, 1, -1, 2, 1],
    ),
    (
        "exponent_sum",
        "fixture_rnd03",
        3,
        &[2, 2, -1, -1, -2, 2, 2, 1, 1, -1, 2, 1],
    ),
    (
        "braid_closure",
        "fixture_rnd04",
        4,
        &[-3, -3, -3, -2, 3, 1, 1, -1],
    ),
    (
        "exponent_sum",
        "fixture_rnd04",
        4,
        &[-3, -3, -3, -2, 3, 1, 1, -1],
    ),
    (
        "braid_closure",
        "fixture_rnd05",
        5,
        &[-3, 4, -4, 4, 4, 2, -3, 3, 3, -1, 3, 3, 3],
    ),
    (
        "exponent_sum",
        "fixture_rnd05",
        5,
        &[-3, 4, -4, 4, 4, 2, -3, 3, 3, -1, 3, 3, 3],
    ),
    (
        "braid_closure",
        "fixture_rnd06",
        3,
        &[-2, -1, -2, -1, 1, -1, -2, -2, -2],
    ),
    (
        "exponent_sum",
        "fixture_rnd06",
        3,
        &[-2, -1, -2, -1, 1, -1, -2, -2, -2],
    ),
    (
        "braid_closure",
        "fixture_rnd07",
        4,
        &[-2, -2, -3, 1, 1, 2, -3, -3, 3, 3, -2, -3, -1, -1],
    ),
    (
        "exponent_sum",
        "fixture_rnd07",
        4,
        &[-2, -2, -3, 1, 1, 2, -3, -3, 3, 3, -2, -3, -1, -1],
    ),
    (
        "braid_closure",
        "fixture_rnd08",
        5,
        &[1, 1, -4, -4, -2, -2, -3, -3, 1, -2],
    ),
    (
        "exponent_sum",
        "fixture_rnd08",
        5,
        &[1, 1, -4, -4, -2, -2, -3, -3, 1, -2],
    ),
    ("braid_closure", "fixture_rnd09", 3, &[1, 2, 1, 2, -1, -1]),
    ("exponent_sum", "fixture_rnd09", 3, &[1, 2, 1, 2, -1, -1]),
    (
        "braid_closure",
        "fixture_rnd10",
        4,
        &[3, -1, -2, 3, 1, 1, 2, 1, -3, 2, -3],
    ),
    (
        "exponent_sum",
        "fixture_rnd10",
        4,
        &[3, -1, -2, 3, 1, 1, 2, 1, -3, 2, -3],
    ),
    (
        "braid_closure",
        "fixture_rnd11",
        5,
        &[-4, -3, 1, -2, -2, -2, -4],
    ),
    (
        "exponent_sum",
        "fixture_rnd11",
        5,
        &[-4, -3, 1, -2, -2, -2, -4],
    ),
    (
        "braid_closure",
        "fixture_rnd12",
        3,
        &[2, -1, 1, 2, -2, 2, -2, 1, 1, 2, -1, 1],
    ),
    (
        "exponent_sum",
        "fixture_rnd12",
        3,
        &[2, -1, 1, 2, -2, 2, -2, 1, 1, 2, -1, 1],
    ),
    (
        "braid_closure",
        "fixture_rnd13",
        4,
        &[-1, 3, 3, -1, 1, -2, 2, -2],
    ),
    (
        "exponent_sum",
        "fixture_rnd13",
        4,
        &[-1, 3, 3, -1, 1, -2, 2, -2],
    ),
    (
        "braid_closure",
        "fixture_rnd15",
        3,
        &[-2, 2, 1, -1, 2, -2, 1, 2, 1],
    ),
    (
        "exponent_sum",
        "fixture_rnd15",
        3,
        &[-2, 2, 1, -1, 2, -2, 1, 2, 1],
    ),
    (
        "braid_closure",
        "fixture_rnd16",
        4,
        &[-2, -3, -1, -1, 1, -1, 3, 1, 2, -2, 1, -1, -3, -2],
    ),
    (
        "exponent_sum",
        "fixture_rnd16",
        4,
        &[-2, -3, -1, -1, 1, -1, 3, 1, 2, -2, 1, -1, -3, -2],
    ),
    (
        "braid_closure",
        "fixture_rnd17",
        5,
        &[-2, 4, 2, -3, -1, -4, -3, 2, -1, -3],
    ),
    (
        "exponent_sum",
        "fixture_rnd17",
        5,
        &[-2, 4, 2, -3, -1, -4, -3, 2, -1, -3],
    ),
    ("braid_closure", "fixture_rnd18", 3, &[2, -2, 2, 1, 2, 1]),
    ("exponent_sum", "fixture_rnd18", 3, &[2, -2, 2, 1, 2, 1]),
    (
        "braid_closure",
        "fixture_rnd19",
        4,
        &[1, -3, -3, -1, -3, -3, -3, -1, -2, -3, -3],
    ),
    (
        "exponent_sum",
        "fixture_rnd19",
        4,
        &[1, -3, -3, -1, -3, -3, -3, -1, -2, -3, -3],
    ),
    (
        "braid_closure",
        "fixture_rnd20",
        5,
        &[-3, -4, 1, 1, 2, 4, 4],
    ),
    ("exponent_sum", "fixture_rnd20", 5, &[-3, -4, 1, 1, 2, 4, 4]),
    (
        "braid_closure",
        "fixture_rnd21",
        3,
        &[2, -1, 2, 1, 1, 2, -1, -2, 2, 2, -1, 1],
    ),
    (
        "exponent_sum",
        "fixture_rnd21",
        3,
        &[2, -1, 2, 1, 1, 2, -1, -2, 2, 2, -1, 1],
    ),
    (
        "braid_closure",
        "fixture_rnd22",
        4,
        &[-3, -3, 1, -3, -1, 1, -2, 1],
    ),
    (
        "exponent_sum",
        "fixture_rnd22",
        4,
        &[-3, -3, 1, -3, -1, 1, -2, 1],
    ),
    (
        "braid_closure",
        "fixture_rnd23",
        5,
        &[-1, 1, 4, -4, -4, 3, 3, -2, 2, 4, -3, 2, 2],
    ),
    (
        "exponent_sum",
        "fixture_rnd23",
        5,
        &[-1, 1, 4, -4, -4, 3, 3, -2, 2, 4, -3, 2, 2],
    ),
    (
        "braid_closure",
        "fixture_t2_21",
        2,
        &[
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        ],
    ),
    (
        "exponent_sum",
        "fixture_t2_21",
        2,
        &[
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        ],
    ),
    (
        "braid_closure",
        "fixture_t2_25",
        2,
        &[
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        ],
    ),
    (
        "exponent_sum",
        "fixture_t2_25",
        2,
        &[
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        ],
    ),
    ("braid_closure", "fixture_empty", 2, &[]),
    ("exponent_sum", "fixture_empty", 2, &[]),
    ("braid_closure", "fixture_untouched", 3, &[1, 1]),
    ("exponent_sum", "fixture_untouched", 3, &[1, 1]),
    ("braid_closure", "fixture_split_free", 4, &[1, 2, 1]),
    ("exponent_sum", "fixture_split_free", 4, &[1, 2, 1]),
    ("braid_closure", "fixture_one_strand", 1, &[]),
    ("exponent_sum", "fixture_one_strand", 1, &[]),
    ("braid_closure", "fixture_seventeen", 17, &[1]),
    ("exponent_sum", "fixture_seventeen", 17, &[1]),
    ("braid_closure", "fixture_zero_letter", 3, &[1, 0]),
    ("exponent_sum", "fixture_zero_letter", 3, &[1, 0]),
    ("braid_closure", "fixture_big_letter", 3, &[1, 3]),
    ("exponent_sum", "fixture_big_letter", 3, &[1, 3]),
    (
        "braid_closure",
        "fixture_long",
        3,
        &[
            1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1,
            2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2,
            1, 2, 1, 2, 1, 2, 1,
        ],
    ),
    (
        "exponent_sum",
        "fixture_long",
        3,
        &[
            1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1,
            2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2,
            1, 2, 1, 2, 1, 2, 1,
        ],
    ),
    (
        "braid_closure",
        "fixture_len64_s16",
        16,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
            12, 13, 14, 15, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 1, 2, 3, 4, 5, 6, 7,
            8, 9, 10, 11, 12, 13, 14, 15, 1, 2, 3, 4,
        ],
    ),
    (
        "exponent_sum",
        "fixture_len64_s16",
        16,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
            12, 13, 14, 15, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 1, 2, 3, 4, 5, 6, 7,
            8, 9, 10, 11, 12, 13, 14, 15, 1, 2, 3, 4,
        ],
    ),
];

pub(super) fn cases(out: &mut String) {
    for &(function, case, n, letters) in FIXTURE_INPUTS {
        record(out, function, case, n, letters);
    }
    let normal: &[(usize, &[i8])] = &[(3, &[1, -2, 2]), (4, &[]), (16, &[15; 64]), (2, &[-1])];
    for function in [
        "BraidWord.new",
        "BraidWord.strands",
        "BraidWord.letters",
        "BraidWord.len",
        "BraidWord.is_empty",
        "BraidWord.inverse",
    ] {
        for (i, &(n, letters)) in normal.iter().enumerate() {
            record(out, function, &format!("normal_{i}"), n, letters);
        }
    }
    let errors: &[(usize, &[i8])] = &[
        (0, &[]),
        (1, &[]),
        (17, &[1]),
        (usize::MAX, &[]),
        (3, &[0]),
        (3, &[-3]),
        (3, &[3]),
        (3, &[i8::MIN]),
        (3, &[i8::MAX]),
        (3, &[1; 65]),
        (3, &[0; 65]),
        (1, &[0; 65]),
    ];
    for (i, &(n, letters)) in errors.iter().enumerate() {
        record(out, "BraidWord.new", &format!("error_{i}"), n, letters);
    }
    let edges: &[(usize, &[i8])] = &[
        (2, &[]),
        (3, &[1, 1]),
        (4, &[1, 2, 1]),
        (2, &[1; 64]),
        (2, &[-1; 64]),
        (16, &[]),
        (16, &[15; 64]),
        (16, &[-15; 64]),
        (2, &[1, 1, 1]),
        (3, &[1, -2, 1, -2]),
        (3, &[1, 2, 1, 2, 1, 2, 1, 2]),
        (4, &[1, -2, 3, 3, -1, 2, 2]),
        (5, &[4, 3, 2, 1, -1, -2, 3, 4, 4]),
        (16, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
    ];
    for function in ["braid_closure", "exponent_sum"] {
        for (i, &(n, letters)) in edges.iter().enumerate() {
            record(out, function, &format!("edge_{i}"), n, letters);
        }
    }
}
