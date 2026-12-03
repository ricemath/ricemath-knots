//! A WebAssembly module with a plain C ABI over `ricemath-knots`: one numbered call, f64 lists, no import.
//! The host writes the argument list, calls a function by number, then reads the result list or the detail.
//! An integer wider than 53 bits travels as its bit pattern in an f64 slot.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_knots::{
    BraidWord, Error, LaurentPoly, POLY2_V_MAX, POLY2_V_MIN, POLY2_Z_MAX, POLY2_Z_MIN, PdCode,
    Poly2, alexander, bracket, braids, colorings, dehornoy, diagram, homfly, moves,
};
use ricemath_knots_capi::{RmKnotsErrorDetail, fault_at, fault_of};

/// Status of a bad call: a wrong count, an unknown number, or a value that is not an integer.
pub const RM_KNOTS_WASM_BAD_CALL: i32 = 100;
/// The most values in an argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 31] = [
    c"alexander_polynomial",
    c"conway_polynomial",
    c"knot_determinant",
    c"arf_invariant",
    c"braid_closure",
    c"exponent_sum",
    c"fox_coloring_count",
    c"is_tricolorable",
    c"fox_coloring_count_mod",
    c"is_fox_colorable",
    c"handle_reduce",
    c"is_trivial_braid",
    c"braids_equal",
    c"sigma_compare",
    c"burau_matrix",
    c"component_count",
    c"writhe",
    c"linking_number",
    c"kauffman_bracket",
    c"jones_polynomial",
    c"all_a_state_circles",
    c"all_b_state_circles",
    c"is_plus_adequate",
    c"is_minus_adequate",
    c"homfly_polynomial",
    c"braid_index_lower_bound",
    c"mirror",
    c"seifert_circle_count",
    c"is_alternating",
    c"kink_count",
    c"remove_kinks",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is malformed; the status is 100.
    BadCall(&'static str),
    /// A core error with its C status and detail.
    Core(ricemath_knots_capi::Fault),
}

const FEW: Fault = Fault::BadCall("wrong number of values");
const NOT_INT: Fault = Fault::BadCall("a value is not a small integer");

struct Reader<'a>(&'a [f64]);

impl Reader<'_> {
    fn num(&mut self) -> Result<f64, Fault> {
        let (x, rest) = self.0.split_first().ok_or(FEW)?;
        self.0 = rest;
        Ok(*x)
    }
    fn int(&mut self) -> Result<i64, Fault> {
        int(self.num()?)
    }
    fn take(&mut self, n: usize) -> Result<&[f64], Fault> {
        let (head, rest) = self.0.split_at_checked(n).ok_or(FEW)?;
        self.0 = rest;
        Ok(head)
    }
    fn rest(&mut self) -> &[f64] {
        core::mem::take(&mut self.0)
    }
}

fn int(x: f64) -> Result<i64, Fault> {
    if !x.is_finite() || x.trunc().to_bits() != x.to_bits() || x.abs() > 9_007_199_254_740_992.0 {
        return Err(NOT_INT);
    }
    // Decode the integer from its bits: x is integral and at most 2^53, so no bit is lost.
    let bits = x.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7ff).map_err(|_| NOT_INT)? - 1075;
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
    let magnitude = if bits << 1 == 0 {
        0
    } else if exponent < 0 {
        mantissa.checked_shr(exponent.unsigned_abs()).unwrap_or(0)
    } else {
        mantissa << exponent
    };
    let value = i64::try_from(magnitude).map_err(|_| NOT_INT)?;
    Ok(if bits >> 63 == 1 { -value } else { value })
}

fn pd_of(values: &[f64]) -> Result<PdCode, Fault> {
    let mut crossings = Vec::new();
    for c in values.chunks_exact(4) {
        let mut row = [0_u8; 4];
        for (dst, src) in row.iter_mut().zip(c) {
            *dst = u8::try_from(int(*src)?).map_err(|_| NOT_INT)?;
        }
        crossings.push(row);
    }
    if values.len() % 4 != 0 {
        return Err(FEW);
    }
    PdCode::new(&crossings).map_err(|e| Fault::Core(fault_at(&e, 0)))
}

fn word_of(strands: i64, letters: &[f64], position: usize) -> Result<BraidWord, Fault> {
    let mut list = Vec::new();
    for x in letters {
        list.push(i8::try_from(int(*x)?).map_err(|_| NOT_INT)?);
    }
    let n = usize::try_from(strands).map_err(|_| NOT_INT)?;
    BraidWord::new(n, &list).map_err(|e| Fault::Core(fault_at(&e, position)))
}

fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}
fn bits(c: i64) -> f64 {
    f64::from_bits(u64::from_ne_bytes(c.to_ne_bytes()))
}
fn flag(out: &mut Vec<f64>, b: bool) {
    out.push(f64::from(u8::from(b)));
}
fn wide(out: &mut Vec<f64>, v: u128) {
    out.push(f64::from_bits(
        u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0),
    ));
    out.push(f64::from_bits(u64::try_from(v >> 64).unwrap_or(0)));
}
fn laurent(out: &mut Vec<f64>, p: &LaurentPoly) {
    out.push(f64::from(p.low_exponent().unwrap_or(0)));
    out.push(num(p.coefficients().len()));
    out.extend(p.coefficients().iter().map(|c| bits(*c)));
}
fn poly2(out: &mut Vec<f64>, p: &Poly2) {
    let mut terms = Vec::new();
    for v in POLY2_V_MIN..=POLY2_V_MAX {
        for z in POLY2_Z_MIN..=POLY2_Z_MAX {
            let c = p.coefficient(v, z);
            if c != 0 {
                terms.extend([f64::from(v), f64::from(z), bits(c)]);
            }
        }
    }
    out.push(num(terms.len() / 3));
    out.append(&mut terms);
}
fn image(out: &mut Vec<f64>, pd: &PdCode) {
    out.push(num(pd.crossing_count()));
    for c in pd.crossings() {
        out.extend(c.iter().map(|l| f64::from(*l)));
    }
    out.extend((0..pd.crossing_count()).map(|i| f64::from(pd.sign(i).unwrap_or(0))));
}

fn braid_call(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let strands = r.int()?;
    let b = word_of(strands, r.rest(), 0)?;
    let e = |e: Error| Fault::Core(fault_of(&e, &["b"]));
    match f {
        4 => image(out, &braids::braid_closure(&b).map_err(e)?),
        5 => out.push(f64::from(braids::exponent_sum(&b))),
        10 => {
            let w = dehornoy::handle_reduce(&b).map_err(e)?;
            out.extend([num(w.strands()), num(w.len())]);
            out.extend(w.letters().iter().map(|l| f64::from(*l)));
        }
        11 => flag(out, dehornoy::is_trivial_braid(&b).map_err(e)?),
        _ => {
            let mut matrix = vec![LaurentPoly::zero(); b.strands() * b.strands()];
            dehornoy::burau_matrix(&b, &mut matrix).map_err(e)?;
            for p in &matrix {
                laurent(out, p);
            }
        }
    }
    Ok(())
}

fn pair_call(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let len = usize::try_from(r.int()?).map_err(|_| NOT_INT)?;
    let strands = r.int()?;
    let a = word_of(strands, r.take(len)?, 0)?;
    let strands = r.int()?;
    let b = word_of(strands, r.rest(), 1)?;
    let e = |e: Error| Fault::Core(fault_of(&e, &["a", "b"]));
    if f == 12 {
        flag(out, dehornoy::braids_equal(&a, &b).map_err(e)?);
    } else {
        out.push(f64::from(dehornoy::sigma_compare(&a, &b).map_err(e)? as i8));
    }
    Ok(())
}

fn polynomial_call(
    f: u32,
    pd: &PdCode,
    e: impl Fn(Error) -> Fault,
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    match f {
        0 => laurent(out, &alexander::alexander_polynomial(pd).map_err(e)?),
        1 => laurent(out, &alexander::conway_polynomial(pd).map_err(e)?),
        18 => laurent(out, &bracket::kauffman_bracket(pd).map_err(e)?),
        19 => laurent(out, &bracket::jones_polynomial(pd).map_err(e)?),
        _ => poly2(out, &homfly::homfly_polynomial(pd).map_err(e)?),
    }
    Ok(())
}

fn pd_call(f: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let first = if matches!(f, 6 | 8 | 9 | 17) {
        r.int()?
    } else {
        0
    };
    let second = if f == 17 { r.int()? } else { 0 };
    let pd = pd_of(r.rest())?;
    let names: &[&str] = match f {
        6 => &["pd", "p"],
        8 | 9 => &["pd", "n"],
        17 => &["pd", "i", "j"],
        _ => &["pd"],
    };
    let e = |e: Error| Fault::Core(fault_of(&e, names));
    let n = u32::try_from(first).map_err(|_| NOT_INT);
    let index = |x: i64| usize::try_from(x).map_err(|_| NOT_INT);
    match f {
        0 | 1 | 18 | 19 | 24 => return polynomial_call(f, &pd, e, out),
        2 => out.push(f64::from_bits(alexander::knot_determinant(&pd).map_err(e)?)),
        3 => out.push(f64::from(alexander::arf_invariant(&pd).map_err(e)?)),
        6 => wide(out, colorings::fox_coloring_count(&pd, n?).map_err(e)?),
        7 => flag(out, colorings::is_tricolorable(&pd)),
        8 => wide(out, colorings::fox_coloring_count_mod(&pd, n?).map_err(e)?),
        9 => flag(out, colorings::is_fox_colorable(&pd, n?).map_err(e)?),
        15 => out.push(num(diagram::component_count(&pd))),
        16 => out.push(f64::from(diagram::writhe(&pd))),
        17 => out.push(f64::from(
            diagram::linking_number(&pd, index(first)?, index(second)?).map_err(e)?,
        )),
        20 => out.push(num(bracket::all_a_state_circles(&pd))),
        21 => out.push(num(bracket::all_b_state_circles(&pd))),
        22 => flag(out, bracket::is_plus_adequate(&pd)),
        23 => flag(out, bracket::is_minus_adequate(&pd)),
        25 => out.push(num(homfly::braid_index_lower_bound(&pd).map_err(e)?)),
        26 => image(out, &moves::mirror(&pd)),
        27 => out.push(num(moves::seifert_circle_count(&pd))),
        28 => flag(out, moves::is_alternating(&pd)),
        29 => out.push(num(moves::kink_count(&pd))),
        _ => {
            let (q, k) = moves::remove_kinks(&pd).map_err(e)?;
            image(out, &q);
            out.push(num(k));
        }
    }
    Ok(())
}

/// Call a function by number. The list layouts are in `docs/wasm.md`.
///
/// # Errors
/// `BadCall` for a wrong count, an unknown number or too many values; `Core` for a core error.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let mut r = Reader(args);
    let result = match function {
        4 | 5 | 10 | 11 | 14 => braid_call(function, &mut r, out),
        12 | 13 => pair_call(function, &mut r, out),
        0..=30 => pd_call(function, &mut r, out),
        _ => Err(Fault::BadCall("unknown function")),
    };
    if result.is_err() {
        out.clear();
    }
    result
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmKnotsErrorDetail,
}

fn blank(code: i32) -> RmKnotsErrorDetail {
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

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: blank(0) });
}

fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

/// Run a function on the stored argument list; returns the status.
#[must_use]
pub fn run(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State {
            args,
            result,
            detail,
        } = &mut *s;
        match call(function, args, result) {
            Ok(()) => *detail = blank(0),
            Err(Fault::BadCall(_)) => *detail = blank(RM_KNOTS_WASM_BAD_CALL),
            Err(Fault::Core(f)) => *detail = f.detail(),
        }
        detail.code
    })
}

/// Size the argument list to `count` values and return its address; 0 if `count` is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_args(count: u32) -> u32 {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    if n > MAX_VALUES {
        return 0;
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(n, 0.0);
        addr(s.args.as_ptr())
    })
}
/// Call a function by number; 0, a C status of the C library, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_call(function: u32) -> i32 {
    run(function)
}
/// Address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_result_ptr() -> u32 {
    STATE.with(|s| addr(s.borrow().result.as_ptr()))
}
/// Number of f64 values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0))
}
/// Address of the error detail record (`RmKnotsErrorDetail` of the C library).
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_error_ptr() -> u32 {
    STATE.with(|s| addr(&raw const s.borrow().detail))
}
/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of a function, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |name| addr(name.as_ptr()))
}
/// Address of the NUL-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_status_name(status: i32) -> u32 {
    if status == RM_KNOTS_WASM_BAD_CALL {
        return addr(c"bad_call".as_ptr());
    }
    addr(ricemath_knots_capi::rm_knots_error_kind_name(status))
}
/// Address of the NUL-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_wasm_version() -> u32 {
    addr(ricemath_knots_capi::rm_knots_version())
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use ricemath_knots::{MAX_BRACKET_CROSSINGS, MAX_HOMFLY_CROSSINGS};
    const T: [[u8; 4]; 3] = [[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]];
    fn flat(c: &[[u8; 4]]) -> Vec<f64> { c.iter().flatten().map(|x| f64::from(*x)).collect() }
    fn exec(f: u32, args: &[f64]) -> (i32, Vec<f64>, RmKnotsErrorDetail) {
        STATE.with(|s| {
            s.borrow_mut().args = args.to_vec();
            let status = run(f);
            let s = s.borrow();
            (status, s.result.clone(), s.detail)
        })
    }
    macro_rules! same { ($a:expr, $b:expr) => { assert_eq!($a.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), $b.iter().map(|x| x.to_bits()).collect::<Vec<_>>()) }; }
    fn go(f: u32, args: &[f64]) -> Vec<f64> { let (status, out, _) = exec(f, args); assert_eq!(status, 0); out }
    fn lp(p: &LaurentPoly) -> Vec<f64> { let mut o = Vec::new(); laurent(&mut o, p); o }
    fn field(d: &RmKnotsErrorDetail) -> String {
        let b: Vec<u8> = d.field.iter().map(|c| u8::from_ne_bytes(c.to_ne_bytes())).collect();
        CStr::from_bytes_until_nul(&b).unwrap().to_str().unwrap().to_owned()
    }
    fn img(pd: &PdCode) -> Vec<f64> { let mut o = Vec::new(); image(&mut o, pd); o }
    fn n(x: usize) -> Vec<f64> { vec![num(x)] }
    fn f(x: i32) -> Vec<f64> { vec![f64::from(x)] }
    fn b(x: bool) -> Vec<f64> { f(i32::from(x)) }
    #[test] fn pd_functions_equal_core() {
        let pd = PdCode::new(&T).unwrap(); let a = flat(&T);
        let with = |first: &[f64]| [first, &a].concat();
        same!(go(0, &a), lp(&alexander::alexander_polynomial(&pd).unwrap()));
        same!(go(1, &a), lp(&alexander::conway_polynomial(&pd).unwrap()));
        same!(go(2, &a), [f64::from_bits(3)]);
        same!(go(3, &a), f(i32::from(alexander::arf_invariant(&pd).unwrap())));
        same!(go(6, &with(&[3.0])), [f64::from_bits(9), 0.0]);
        same!(go(7, &a), b(colorings::is_tricolorable(&pd)));
        same!(go(8, &with(&[5.0])), [f64::from_bits(u64::try_from(colorings::fox_coloring_count_mod(&pd, 5).unwrap()).unwrap()), 0.0]);
        same!(go(9, &with(&[3.0])), b(colorings::is_fox_colorable(&pd, 3).unwrap()));
        same!(go(15, &a), n(diagram::component_count(&pd)));
        same!(go(16, &a), f(diagram::writhe(&pd)));
    }
    #[test] fn pd_polynomials_and_images_equal_core() {
        let pd = PdCode::new(&T).unwrap(); let a = flat(&T);
        same!(go(18, &a), lp(&bracket::kauffman_bracket(&pd).unwrap()));
        same!(go(19, &a), lp(&bracket::jones_polynomial(&pd).unwrap()));
        same!(go(20, &a), n(bracket::all_a_state_circles(&pd)));
        same!(go(21, &a), n(bracket::all_b_state_circles(&pd)));
        same!(go(22, &a), b(bracket::is_plus_adequate(&pd)));
        same!(go(23, &a), b(bracket::is_minus_adequate(&pd)));
        let h = homfly::homfly_polynomial(&pd).unwrap(); let mut want = Vec::new(); poly2(&mut want, &h);
        same!(go(24, &a), want);
        same!(go(25, &a), n(homfly::braid_index_lower_bound(&pd).unwrap()));
        same!(go(26, &a), img(&moves::mirror(&pd)));
        same!(go(27, &a), n(moves::seifert_circle_count(&pd)));
        same!(go(28, &a), b(moves::is_alternating(&pd)));
        same!(go(29, &a), n(moves::kink_count(&pd)));
        let (q, k) = moves::remove_kinks(&pd).unwrap();
        same!(go(30, &a), [img(&q), n(k)].concat());
    }
    #[test] fn braid_functions_equal_core() {
        let w = BraidWord::new(2, &[1, 1, 1]).unwrap(); let a = [2.0, 1.0, 1.0, 1.0];
        same!(go(4, &a), img(&braids::braid_closure(&w).unwrap()));
        same!(go(5, &a), f(braids::exponent_sum(&w)));
        let r = dehornoy::handle_reduce(&w).unwrap();
        same!(go(10, &a), [n(r.strands()), n(r.len()), r.letters().iter().map(|l| f64::from(*l)).collect()].concat());
        same!(go(11, &a), b(dehornoy::is_trivial_braid(&w).unwrap()));
        let mut m = [LaurentPoly::zero(); 4]; dehornoy::burau_matrix(&w, &mut m).unwrap();
        same!(go(14, &a), m.iter().flat_map(lp).collect::<Vec<_>>());
        let e = BraidWord::new(2, &[1]).unwrap();
        let pair = [3.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0];
        same!(go(12, &pair), b(dehornoy::braids_equal(&w, &e).unwrap()));
        same!(go(13, &pair), f(i32::from(dehornoy::sigma_compare(&w, &e).unwrap() as i8)));
    }
    #[test] fn linking_number_equals_core() {
        let pd = PdCode::new(&[[1, 4, 2, 3], [3, 2, 4, 1]]).unwrap();
        let args = [&[0.0, 1.0][..], &flat(&[[1, 4, 2, 3], [3, 2, 4, 1]])].concat();
        same!(go(17, &args), f(diagram::linking_number(&pd, 0, 1).unwrap()));
    }
    fn braid_pd(len: usize) -> Vec<f64> {
        flat(braids::braid_closure(&BraidWord::new(2, &vec![1; len]).unwrap()).unwrap().crossings())
    }
    #[test] fn core_errors_give_c_code_and_detail() {
        let a = flat(&T);
        let (s, out, d) = exec(6, &[&[4.0][..], &a].concat());
        assert_eq!((s, d.code, field(&d)), (513, 513, "p".to_owned())); assert_eq!(out.len(), 0);
        let (s, _, d) = exec(17, &[&[5.0, 0.0][..], &a].concat()); assert_eq!((s, field(&d)), (513, "i".to_owned()));
        let (s, _, d) = exec(5, &[1.0, 1.0]); assert_eq!((s, field(&d)), (257, "strands".to_owned()));
        let (s, _, d) = exec(12, &[1.0, 2.0, 1.0, 3.0, 1.0]); assert_eq!((s, field(&d)), (513, "b".to_owned()));
        let (s, _, d) = exec(0, &braid_pd(MAX_ALEXANDER + 1)); assert_eq!((s, field(&d)), (257, "pd".to_owned()));
        let (s, _, d) = exec(18, &braid_pd(MAX_BRACKET_CROSSINGS + 1)); assert_eq!((s, field(&d)), (257, "pd".to_owned()));
        let (s, _, d) = exec(24, &braid_pd(MAX_HOMFLY_CROSSINGS + 1)); assert_eq!((s, field(&d)), (257, "pd".to_owned()));
    }
    const MAX_ALEXANDER: usize = ricemath_knots::MAX_ALEXANDER_CROSSINGS;
    #[test] fn bad_calls_give_100_and_empty_result() {
        let a = flat(&T);
        for (function, args) in [(0, vec![1.0, 2.0, 3.0]), (5, vec![]), (12, vec![1.0]), (6, vec![]), (31, a.clone()), (u32::MAX, a.clone()), (0, vec![f64::NAN; 4]), (0, vec![0.5; 4])] {
            let (s, out, d) = exec(function, &args);
            assert_eq!((s, d.code), (100, 100)); assert_eq!(out.len(), 0);
        }
        let mut out = vec![1.0]; let long = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(call(0, &long, &mut out), Err(Fault::BadCall(_)))); assert_eq!(out.len(), 0);
    }
    #[test] fn names_and_exports() {
        assert_eq!(FUNCTION_NAMES.len(), 31); assert_eq!(rm_knots_wasm_function_count(), 31);
        for (i, name) in FUNCTION_NAMES.iter().enumerate() { assert!(FUNCTION_NAMES.iter().skip(i + 1).all(|o| o != name)); }
        // A native address does not fit 32 bits, so only the wasm32 build checks the addresses.
        assert_eq!(rm_knots_wasm_function_name(31), 0); assert_eq!(rm_knots_wasm_args(4_294_967_295), 0);
        rm_knots_wasm_args(12); STATE.with(|s| s.borrow_mut().args.copy_from_slice(&flat(&T)));
        assert_eq!(rm_knots_wasm_call(7), 0); assert_eq!(rm_knots_wasm_result_len(), 1);
        assert_eq!(rm_knots_wasm_call(99), 100); assert_eq!(rm_knots_wasm_result_len(), 0);
    }
}
