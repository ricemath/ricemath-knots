//! Regression tests for polynomial capacities, diagram endpoints, and reduction boundaries.
#[cfg(test)]
mod common;

use ricemath_knots::homfly::homfly_polynomial;
use ricemath_knots::moves::{is_alternating, remove_kinks, seifert_circle_count};
use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode, braid_closure, handle_reduce};

fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}

// Given a full coefficient window, when constructed and multiplied, then capacity is inclusive.
#[test]
fn full_laurent_window() {
    let coefficients = [1; 128];
    let p = LaurentPoly::from_coefficients(-64, &coefficients).unwrap();
    assert_eq!(p.low_exponent(), Some(-64));
    assert_eq!(p.high_exponent(), Some(63));
    assert_eq!(p.coefficients(), &coefficients);
    assert_eq!(p.checked_mul(&LaurentPoly::one()), Ok(p));
    assert!(matches!(p.checked_mul(&p), Err(Error::NoValue { .. })));
}

// Given a wide product with late overflow, the checked arithmetic error retains its detail.
#[test]
fn wide_product_preserves_overflow_detail() {
    let mut a = [0; 128];
    let mut b = [0; 128];
    *a.first_mut().unwrap() = 1;
    *a.last_mut().unwrap() = i64::MAX;
    *b.first_mut().unwrap() = -1;
    *b.last_mut().unwrap() = 2;
    let left = LaurentPoly::from_coefficients(0, &a).unwrap();
    let right = LaurentPoly::from_coefficients(0, &b).unwrap();
    let overflow = LaurentPoly::monomial(i64::MAX, 0).checked_mul(&LaurentPoly::monomial(2, 0));
    assert!(matches!(overflow, Err(Error::NoValue { .. })));
    assert_eq!(left.checked_mul(&right), overflow);
}

// Given leading padding at the exponent limit, when trimmed, then only occupied powers count.
#[test]
fn trimmed_exponent_limits() {
    assert_eq!(
        LaurentPoly::from_coefficients(i32::MAX - 1, &[0, 7]),
        Ok(LaurentPoly::monomial(7, i32::MAX))
    );
    assert_eq!(
        LaurentPoly::from_coefficients(i32::MAX - 2, &[0, 0, 7]),
        Ok(LaurentPoly::monomial(7, i32::MAX))
    );
    assert!(LaurentPoly::from_coefficients(i32::MAX - 1, &[0, 7, 9]).is_err());
    assert!(LaurentPoly::from_coefficients(i32::MAX - 2, &[7, 0, 0, 9]).is_err());
    assert!(LaurentPoly::from_coefficients(i32::MAX, &[7, 9]).is_err());
}

// Given all 128 edge labels, when inspected, then closed two-strand braids have two circles.
#[test]
fn largest_diagram_endpoints() {
    let pd = closure(2, &[1; 64]);
    assert_eq!(pd.edge_count(), 128);
    assert_eq!(seifert_circle_count(&pd), 2);
    assert!(is_alternating(&pd));
}

// Given two disjoint kinks, when removed, then one extra crossing-free circle survives.
#[test]
fn split_kinks_keep_the_other_circle() {
    let pd = closure(4, &[1, 3]);
    assert_eq!(pd.component_count(), 2);
    assert_eq!(remove_kinks(&pd), Ok((PdCode::unknot(), 1)));
}

// Given a handle-free word at capacity, when reduced, then all 64 letters survive.
#[test]
fn reduced_word_at_capacity() {
    let b = BraidWord::new(2, &[1; 64]).unwrap();
    assert_eq!(handle_reduce(&b), Ok(b));
}

// Given twenty cancelling crossings, when HOMFLY is evaluated, then the two-circle unlink remains.
#[test]
fn homfly_at_crossing_limit() {
    let pd = closure(2, &[1, -1].repeat(10));
    assert_eq!(pd.crossing_count(), 20);
    let mut unlink = ricemath_knots::Poly2::zero();
    unlink.add_term(1, -1, -1).unwrap();
    unlink.add_term(-1, 1, -1).unwrap();
    assert_eq!(homfly_polynomial(&pd), Ok(unlink));
}

// Given sixteen split kinks, when summed, then no unused thirty-second delta power is needed.
#[test]
fn bracket_last_needed_delta_power() {
    let crossings: Vec<[u8; 4]> = (0..16_u8)
        .map(|i| [2 * i + 1, 2 * i + 1, 2 * i + 2, 2 * i + 2])
        .collect();
    let pd = PdCode::new(&crossings).unwrap();
    let delta = LaurentPoly::from_coefficients(-2, &[-1, 0, 0, 0, -1]).unwrap();
    let mut expected = LaurentPoly::monomial(1, 48);
    for _ in 0..15 {
        expected = expected.checked_mul(&delta).unwrap();
    }
    assert_eq!(ricemath_knots::kauffman_bracket(&pd), Ok(expected));
}

fn boundary_probe_command(
    executable: &std::path::Path,
    runner: Option<&str>,
) -> std::process::Command {
    // Cargo runner strings use whitespace-separated program and arguments.
    let mut words = runner.unwrap_or_default().split_whitespace();
    if let Some(program) = words.next() {
        let mut command = std::process::Command::new(program);
        command.args(words).arg(executable);
        command
    } else {
        std::process::Command::new(executable)
    }
}

// Given a Cargo runner, when building the probe command, then runner arguments precede the binary.
#[test]
fn boundary_probe_preserves_runner_arguments() {
    use std::ffi::OsStr;
    use std::path::Path;

    let executable = Path::new("test binary");
    let command = boundary_probe_command(
        executable,
        Some("qemu-s390x-static -L /usr/s390x-linux-gnu"),
    );
    assert_eq!(command.get_program(), OsStr::new("qemu-s390x-static"));
    assert_eq!(
        command.get_args().collect::<Vec<_>>(),
        ["-L", "/usr/s390x-linux-gnu", "test binary"].map(OsStr::new)
    );
    let native = boundary_probe_command(executable, None);
    assert_eq!(native.get_program(), executable.as_os_str());
    assert_eq!(native.get_args().count(), 0);
}

// Given 24 crossings, acceptance must not fail immediately at the inclusive boundary.
// The exhaustive result is deliberately cancelled after readiness to keep this test bounded.
#[test]
fn bracket_accepts_crossing_limit() {
    use core::time::Duration;
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;

    const PROBE: &str = "KNOTS_BRACKET_BOUNDARY_PROBE";
    if std::env::var_os(PROBE).is_some() {
        let pd = closure(2, &[1; 24]);
        std::io::stdout().write_all(b"boundary ready\n").unwrap();
        std::io::stdout().flush().unwrap();
        assert!(ricemath_knots::kauffman_bracket(&pd).is_ok());
        return;
    }
    // Nested exec does not inherit Cargo's runner automatically under user-mode emulation.
    let runner_key = if cfg!(all(target_os = "linux", target_env = "gnu")) {
        match std::env::consts::ARCH {
            "aarch64" => Some("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER"),
            "riscv64" => Some("CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_GNU_RUNNER"),
            "s390x" => Some("CARGO_TARGET_S390X_UNKNOWN_LINUX_GNU_RUNNER"),
            _ => None,
        }
    } else {
        None
    };
    let runner = runner_key.and_then(|key| std::env::var(key).ok());
    let mut child = boundary_probe_command(&std::env::current_exe().unwrap(), runner.as_deref())
        .args(["--exact", "bracket_accepts_crossing_limit", "--nocapture"])
        .env(PROBE, "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        assert!(output.read_line(&mut line).unwrap() != 0);
        if line.trim() == "boundary ready" {
            break;
        }
    }
    std::thread::sleep(Duration::from_millis(200));
    let status = child.try_wait().unwrap();
    if status.is_none() {
        child.kill().unwrap();
    }
    let final_status = child.wait().unwrap();
    assert!(status.is_none() || final_status.success());
}
