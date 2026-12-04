//! Small exact witnesses for PD validation and composite Fox colouring mutations.
#[cfg(test)]
mod common;

use ricemath_knots::colorings::{fox_coloring_count_mod, is_fox_colorable};
use ricemath_knots::{
    BraidWord, Error, PdCode, braid_closure, is_alternating, seifert_circle_count,
};

#[test]
fn two_edge_component_and_invalid_multiplicities() {
    // Given one kink, when traversed, then its two labels form one cycle.
    let pd = PdCode::new(&[[1, 1, 2, 2]]).unwrap();
    assert_eq!(pd.next_edge(1), Some(2));
    assert_eq!(pd.next_edge(2), Some(1));
    assert_eq!(pd.next_edge(0), None);
    assert_eq!(pd.next_edge(3), None);
    assert_eq!(seifert_circle_count(&pd), 2);
    assert!(is_alternating(&pd));
    // The reason identifies the first failed validation rule, not merely rejection.
    assert_eq!(
        PdCode::new(&[[0, 1, 1, 2]]),
        Err(Error::InvalidInput {
            name: "crossings",
            reason: "a label is outside 1..=2n",
        })
    );
    assert_eq!(
        PdCode::new(&[[1, 1, 1, 2]]),
        Err(Error::InvalidInput {
            name: "crossings",
            reason: "a label appears more than twice",
        })
    );
    for cr in [[[0, 1, 1, 2]], [[1, 1, 1, 2]], [[1, 2, 3, 3]]] {
        assert!(matches!(
            PdCode::new(&cr),
            Err(Error::InvalidInput {
                name: "crossings",
                ..
            })
        ));
    }
}

#[test]
fn composite_counts_match_enumerated_color_assignments() {
    // Given small braid closures, when counted modulo n, then every Fox assignment agrees.
    // Enumeration checks the defining crossing constraint, independently of elimination.
    for letters in [&[1, 1][..], &[1, 1, 1], &[1, -1], &[1, -1, 1]] {
        let pd = braid_closure(&BraidWord::new(2, letters).unwrap()).unwrap();
        for n in [2_u32, 3, 4, 6, 8, 9] {
            let mut expected = 0_u128;
            let mut colors = vec![0; pd.edge_count() + 1];
            for mut assignment in 0..n.pow(u32::try_from(pd.edge_count()).unwrap()) {
                for color in colors.iter_mut().skip(1) {
                    *color = assignment % n;
                    assignment /= n;
                }
                if (0..pd.crossing_count()).all(|x| {
                    let r = pd.roles(x).unwrap();
                    let color = |edge| colors[usize::from(edge)];
                    color(r.over_in) == color(r.over_out)
                        && (color(r.under_in) + color(r.under_out)) % n
                            == (2 * color(r.over_in)) % n
                }) {
                    expected += 1;
                }
            }
            assert_eq!(fox_coloring_count_mod(&pd, n), Ok(expected));
            assert_eq!(is_fox_colorable(&pd, n), Ok(expected > u128::from(n)));
        }
    }
}

#[test]
fn maximum_diagram_seifert_smoothing_has_two_strand_circles() {
    // Given 64 two-strand crossings, oriented smoothing leaves the two braid strands.
    let pd = braid_closure(&BraidWord::new(2, &[1; 64]).unwrap()).unwrap();
    assert_eq!(pd.edge_count(), 128);
    assert_eq!(seifert_circle_count(&pd), 2);
    assert_eq!(pd.next_edge(128), Some(65));
}

#[test]
fn maximum_state_sum_accepts_its_first_state() {
    use core::time::Duration;
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::time::Instant;

    const CHILD: &str = "KNOTS_MAXIMUM_STATE_SUM_PROBE";
    if std::env::var_os(CHILD).is_some() {
        // Disjoint kinks cannot use the canonical two-strand shortcut.
        let crossings = core::array::from_fn::<_, 24, _>(|i| {
            let a = u8::try_from(2 * i + 1).unwrap();
            [a, a, a + 1, a + 1]
        });
        let pd = PdCode::new(&crossings).unwrap();
        println!("state-sum-ready");
        assert!(ricemath_knots::kauffman_bracket(&pd).is_ok());
        return;
    }
    // Given a maximum-size fallback diagram, when its first (all-A) state is
    // accumulated, then column 24 must exist. This probes early rejection only;
    // it cancels the exhaustive calculation instead of checking its polynomial.
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "maximum_state_sum_accepts_its_first_state",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    loop {
        let mut line = String::new();
        assert_ne!(output.read_line(&mut line).unwrap(), 0);
        if line.trim_end().ends_with("state-sum-ready") {
            break;
        }
    }
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(500) {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(
                status.success(),
                "maximum-size state sum rejected its input"
            );
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    child.kill().unwrap();
    child.wait().unwrap();
}
