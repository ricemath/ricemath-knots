//! The comparison table for the Blood ports of diagrams and braids.
//!
//! Each line is one case, with tab-separated fields: the function, the case name, the inputs,
//! and the result. A result is computed here by the Rust library; no result is stored in this
//! file, and the example reads no file. Encodings: an integer is a decimal number; a list
//! joins its items with `,` (`-` when empty); a PD code is its tuples in one list; a boolean
//! is `1` or `0`; an absent value is `None`; an error is `Err`, its variant, the argument
//! name (`-` for no name) and its reason text. The PD functions use no float, so there is no
//! float field in this table.

#[path = "blood_table/alexander.rs"]
mod alexander;
#[path = "blood_table/colorings.rs"]
mod colorings;
#[path = "blood_table/bracket.rs"]
mod bracket;
#[path = "blood_table/braids.rs"]
mod braids;
#[path = "blood_table/dehornoy.rs"]
mod dehornoy;
#[path = "blood_table/diagram.rs"]
mod diagram;
#[path = "blood_table/homfly.rs"]
mod homfly;
#[path = "blood_table/moves.rs"]
mod moves;
#[path = "blood_table/poly.rs"]
mod poly;

use core::fmt::Write as _;
use ricemath_knots::{Error, MAX_CROSSINGS, PdCode, Roles};
use std::io::Write as _;
use std::process::ExitCode;

const TREFOIL: [[u8; 4]; 3] = [[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]];
const KINK: [[u8; 4]; 1] = [[1, 1, 2, 2]];
const TWO_KINKS: [[u8; 4]; 2] = [[1, 1, 2, 2], [3, 3, 4, 4]];

fn list<T: core::fmt::Display>(items: impl IntoIterator<Item = T>) -> String {
    let mut out = String::new();
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{item}");
    }
    if out.is_empty() {
        out.push('-');
    }
    out
}

fn code(crossings: &[[u8; 4]]) -> String {
    list(crossings.iter().flatten())
}

fn role_fields(r: Roles) -> String {
    list([
        r.under_in,
        r.under_out,
        r.over_in,
        r.over_out,
        u8::from(r.positive),
    ])
}

fn roles_list(roles: &[Roles]) -> String {
    let flat: Vec<u8> = roles
        .iter()
        .flat_map(|r| {
            [
                r.under_in,
                r.under_out,
                r.over_in,
                r.over_out,
                u8::from(r.positive),
            ]
        })
        .collect();
    list(flat)
}

fn error_fields(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, reason } => format!("Err\tInvalidInput\t{name}\t{reason}"),
        Error::NoValue { reason } => format!("Err\tNoValue\t-\t{reason}"),
        _ => "Err\tOther\t-\t-".to_owned(),
    }
}

fn pd_fields(pd: &PdCode) -> String {
    let signs = list((0..pd.crossing_count()).map(|x| pd.sign(x).unwrap_or(0)));
    format!(
        "Ok\t{}\t{}\t{}",
        code(pd.crossings()),
        signs,
        pd.component_count()
    )
}

fn pd_result(r: &Result<PdCode, Error>) -> String {
    match r {
        Ok(pd) => pd_fields(pd),
        Err(e) => error_fields(e),
    }
}

fn opt<T: core::fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "None".to_owned(), |x| format!("Some\t{x}"))
}

fn roles_of(pd: &PdCode) -> Vec<Roles> {
    (0..pd.crossing_count())
        .filter_map(|x| pd.roles(x))
        .collect()
}

fn line(out: &mut String, function: &str, case: &str, inputs: &str, result: &str) {
    let _ = writeln!(out, "{function}\t{case}\t{inputs}\t{result}");
}

fn trefoil() -> PdCode {
    PdCode::new(&TREFOIL).unwrap_or_default()
}

fn kink() -> PdCode {
    PdCode::new(&KINK).unwrap_or_default()
}

fn two_kinks() -> PdCode {
    PdCode::new(&TWO_KINKS).unwrap_or_default()
}

fn roles_cases(o: &mut String) {
    let sample = Roles {
        under_in: 1,
        under_out: 2,
        over_in: 3,
        over_out: 4,
        positive: true,
    };
    let negative = Roles {
        positive: false,
        ..sample
    };
    for (case, r) in [
        ("positive", sample),
        ("negative", negative),
        ("default", Roles::default()),
    ] {
        line(o, "Roles.tuple", case, &role_fields(r), &list(r.tuple()));
        line(
            o,
            "Roles.switched",
            case,
            &role_fields(r),
            &role_fields(r.switched()),
        );
    }
}

fn construction_cases(o: &mut String) {
    for case in ["crossings", "component_count", "edge_count"] {
        line(
            o,
            "PdCode.unknot",
            case,
            "-",
            &pd_result(&Ok(PdCode::unknot())),
        );
    }

    let many: Vec<[u8; 4]> = vec![[0; 4]; MAX_CROSSINGS + 1];
    let news: [(&str, Vec<[u8; 4]>); 10] = [
        ("trefoil", TREFOIL.to_vec()),
        ("kink", KINK.to_vec()),
        ("two_kinks", TWO_KINKS.to_vec()),
        ("empty", Vec::new()),
        ("label_outside", vec![[1, 2, 3, 4]]),
        ("label_thrice", vec![[1, 1, 1, 2]]),
        ("label_zero", vec![[0, 1, 1, 2]]),
        ("not_planar", vec![[1, 2, 1, 2]]),
        (
            "no_orientation",
            vec![[2, 4, 5, 1], [4, 6, 3, 5], [6, 2, 1, 3]],
        ),
        ("too_many", many),
    ];
    for (case, crossings) in &news {
        line(
            o,
            "PdCode.new",
            case,
            &code(crossings),
            &pd_result(&PdCode::new(crossings)),
        );
    }
}

fn oriented_cases(o: &mut String) {
    let (trefoil, kink, two) = (trefoil(), kink(), two_kinks());
    let bad_ids = [Roles {
        under_in: 1,
        under_out: 1,
        over_in: 2,
        over_out: 3,
        positive: true,
    }];
    let zero_id = [Roles {
        under_in: 0,
        under_out: 1,
        over_in: 1,
        over_out: 0,
        positive: true,
    }];
    let too_many = vec![Roles::default(); MAX_CROSSINGS + 1];
    let orienteds: [(&str, Vec<Roles>); 7] = [
        ("trefoil", roles_of(&trefoil)),
        ("kink", roles_of(&kink)),
        ("empty", Vec::new()),
        ("repeated_id", bad_ids.to_vec()),
        ("zero_id", zero_id.to_vec()),
        ("too_many", too_many),
        ("two_kinks", roles_of(&two)),
    ];
    for (case, roles) in &orienteds {
        line(
            o,
            "PdCode.from_oriented",
            case,
            &roles_list(roles),
            &pd_result(&PdCode::from_oriented(roles)),
        );
    }
}

fn query_cases(o: &mut String) {
    let (trefoil, kink, two, empty) = (trefoil(), kink(), two_kinks(), PdCode::unknot());
    let diagrams = [
        ("trefoil", &trefoil, code(&TREFOIL)),
        ("kink", &kink, code(&KINK)),
        ("two_kinks", &two, code(&TWO_KINKS)),
        ("unknot", &empty, code(&[])),
    ];
    for (case, pd, input) in &diagrams {
        line(o, "PdCode.crossings", case, input, &code(pd.crossings()));
        line(
            o,
            "PdCode.crossing_count",
            case,
            input,
            &pd.crossing_count().to_string(),
        );
        line(
            o,
            "PdCode.edge_count",
            case,
            input,
            &pd.edge_count().to_string(),
        );
        line(
            o,
            "PdCode.component_count",
            case,
            input,
            &pd.component_count().to_string(),
        );
    }

    for (case, pd, edge) in [
        ("trefoil_6", &trefoil, 6_u8),
        ("trefoil_7", &trefoil, 7),
        ("trefoil_0", &trefoil, 0),
        ("two_kinks_3", &two, 3),
    ] {
        let input = format!("{}\t{edge}", code(pd.crossings()));
        line(
            o,
            "PdCode.component_of",
            case,
            &input,
            &opt(pd.component_of(edge)),
        );
    }
    for (case, pd, edge) in [
        ("trefoil_6", &trefoil, 6_u8),
        ("trefoil_2", &trefoil, 2),
        ("trefoil_0", &trefoil, 0),
        ("trefoil_7", &trefoil, 7),
        ("two_kinks_4", &two, 4),
        ("two_kinks_1", &two, 1),
    ] {
        let input = format!("{}\t{edge}", code(pd.crossings()));
        line(
            o,
            "PdCode.next_edge",
            case,
            &input,
            &opt(pd.next_edge(edge)),
        );
    }
    for (case, pd, x) in [
        ("trefoil_0", &trefoil, 0_usize),
        ("trefoil_1", &trefoil, 1),
        ("trefoil_3", &trefoil, 3),
        ("kink_0", &kink, 0),
    ] {
        let input = format!("{}\t{x}", code(pd.crossings()));
        line(
            o,
            "PdCode.roles",
            case,
            &input,
            &opt(pd.roles(x).map(role_fields)),
        );
        line(o, "PdCode.sign", case, &input, &opt(pd.sign(x)));
    }
}

fn edit_cases(o: &mut String) {
    let (trefoil, kink, two) = (trefoil(), kink(), two_kinks());
    for (case, pd, x) in [
        ("trefoil_1", &trefoil, 1_usize),
        ("trefoil_3", &trefoil, 3),
        ("kink_0", &kink, 0),
        ("two_kinks_1", &two, 1),
    ] {
        let input = format!("{}\t{x}", code(pd.crossings()));
        line(
            o,
            "PdCode.switched",
            case,
            &input,
            &pd_result(&pd.switched(x)),
        );
        let smoothed = match pd.smoothed(x) {
            Ok((d, loops)) => format!("{}\t{loops}", pd_fields(&d)),
            Err(e) => error_fields(&e),
        };
        line(o, "PdCode.smoothed", case, &input, &smoothed);
    }
    let smoothed = match trefoil.smoothed(0) {
        Ok((d, loops)) => format!("{}\t{loops}", pd_fields(&d)),
        Err(e) => error_fields(&e),
    };
    line(
        o,
        "PdCode.smoothed",
        "trefoil_0",
        &format!("{}\t0", code(&TREFOIL)),
        &smoothed,
    );
}

fn error_cases(o: &mut String) {
    let invalid = Error::InvalidInput {
        name: "crossings",
        reason: "r",
    };
    let no_value = Error::NoValue { reason: "r" };
    for (case, e) in [("InvalidInput", invalid), ("NoValue", no_value)] {
        line(o, "Error", case, "-", &format!("{}\t{e}", error_fields(&e)));
    }
}

fn table() -> Result<String, Error> {
    let mut out = String::new();
    roles_cases(&mut out);
    construction_cases(&mut out);
    oriented_cases(&mut out);
    query_cases(&mut out);
    edit_cases(&mut out);
    error_cases(&mut out);
    diagram::cases(&mut out)?;
    braids::cases(&mut out);
    moves::cases(&mut out)?;
    poly::cases(&mut out)?;
    homfly::cases(&mut out)?;
    dehornoy::cases(&mut out);
    bracket::cases(&mut out)?;
    alexander::cases(&mut out)?;
    colorings::cases(&mut out)?;
    Ok(out)
}

fn main() -> ExitCode {
    let Ok(text) = table() else {
        return ExitCode::FAILURE;
    };
    match std::io::stdout().lock().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
