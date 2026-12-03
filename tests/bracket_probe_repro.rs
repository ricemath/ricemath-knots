//! Temporary reproduction of the original cross-target subprocess probe.
#[cfg(test)]
mod common;
use ricemath_knots::{BraidWord, PdCode, braid_closure};
fn closure(strands: usize, letters: &[i8]) -> PdCode {
    braid_closure(&BraidWord::new(strands, letters).unwrap()).unwrap()
}
// Given 24 crossings, acceptance must not fail immediately at the inclusive boundary.
// The exhaustive result is deliberately cancelled after readiness to keep this test bounded.
#[test]
fn bracket_accepts_crossing_limit() {
    use core::time::Duration;
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};

    const PROBE: &str = "KNOTS_BRACKET_BOUNDARY_PROBE";
    if std::env::var_os(PROBE).is_some() {
        let pd = closure(2, &[1; 24]);
        std::io::stdout().write_all(b"boundary ready\n").unwrap();
        std::io::stdout().flush().unwrap();
        assert!(ricemath_knots::kauffman_bracket(&pd).is_ok());
        return;
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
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
