//! A thin C layer over `ricemath-knots`, with no state or allocation.
//! Status is kind + 256 * (argument position + 1); success is zero.
//! Outputs are written once on success and left untouched on error. Strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode, Poly2};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_KNOTS_OK: i32 = 0;
/// An input is invalid.
pub const RM_KNOTS_INVALID_INPUT: i32 = 1;
/// No representable result.
pub const RM_KNOTS_NO_VALUE: i32 = 2;
/// A caller pointer is null.
pub const RM_KNOTS_NULL_POINTER: i32 = 3;
/// A core call panicked.
pub const RM_KNOTS_PANIC: i32 = 4;
/// A future error variant.
pub const RM_KNOTS_UNKNOWN_ERROR: i32 = 5;
/// Maximum crossings in a diagram.
pub const RM_KNOTS_MAX_CROSSINGS: u32 = 64;
/// Maximum letters in a braid.
pub const RM_KNOTS_MAX_LETTERS: u32 = 64;
/// Maximum strands in a braid.
pub const RM_KNOTS_MAX_STRANDS: u32 = 16;

/// Maximum consecutive Laurent coefficients.
pub const RM_KNOTS_LAURENT_TERMS: u32 = 128;
/// Minimum two-variable v exponent.
pub const RM_KNOTS_POLY2_V_MIN: i32 = -32;
/// Maximum two-variable v exponent.
pub const RM_KNOTS_POLY2_V_MAX: i32 = 31;
/// Minimum two-variable z exponent.
pub const RM_KNOTS_POLY2_Z_MIN: i32 = -12;
/// Maximum two-variable z exponent.
pub const RM_KNOTS_POLY2_Z_MAX: i32 = 19;

/// A Laurent polynomial with consecutive coefficients and zero padding.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmKnotsLaurent {
    /// Lowest exponent, or zero for the zero polynomial.
    pub low: i32,
    /// Number of coefficients in use, zero for the zero polynomial.
    pub len: u32,
    /// Coefficient of exponent `low + k` for `k < len`, then zeros.
    pub coeffs: [i64; 128],
}
/// A polynomial in the fixed v and z exponent windows.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmKnotsPoly2 {
    /// Coefficient of `v^a z^b` at `[a + 32][b + 12]`.
    pub coeffs: [[i64; 32]; 64],
}
/// Convert a Laurent polynomial, filling unused coefficients with zeros.
#[must_use]
pub fn laurent_of(p: &LaurentPoly) -> RmKnotsLaurent {
    let mut out = RmKnotsLaurent {
        low: p.low_exponent().unwrap_or(0),
        len: u32::try_from(p.coefficients().len()).unwrap_or(0),
        coeffs: [0; 128],
    };
    for (dst, src) in out.coeffs.iter_mut().zip(p.coefficients()) {
        *dst = *src;
    }
    out
}

// Both writers require a distinct, aligned, writable output of the declared type.
unsafe fn write_output<T: Copy>(p: &T, out: *mut T) {
    // SAFETY: the boundary caller checked null and guarantees validity and alignment.
    unsafe {
        out.write(*p);
    }
}
unsafe fn write_poly2(p: &Poly2, out: *mut RmKnotsPoly2) {
    let rows = out.cast::<[i64; 32]>();
    for (i, a) in (RM_KNOTS_POLY2_V_MIN..=RM_KNOTS_POLY2_V_MAX).enumerate() {
        let mut row = [0; 32];
        for (b, dst) in (RM_KNOTS_POLY2_Z_MIN..=RM_KNOTS_POLY2_Z_MAX).zip(&mut row) {
            *dst = p.coefficient(a, b);
        }
        // SAFETY: repr(C) places 64 contiguous rows at out; i is below 64.
        let dst = unsafe { rows.add(i) };
        // SAFETY: the boundary caller guarantees that the whole output is writable.
        unsafe {
            dst.write(row);
        }
    }
}

/// Validity bit for the expected integer.
pub const RM_KNOTS_DETAIL_EXPECTED: u32 = 1;
/// Validity bit for the found integer.
pub const RM_KNOTS_DETAIL_FOUND: u32 = 2;
/// Validity bit for the index.
pub const RM_KNOTS_DETAIL_INDEX: u32 = 4;
/// Validity bit for the expected real value.
pub const RM_KNOTS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Validity bit for the found real value.
pub const RM_KNOTS_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error information; unset numbers and unused text bytes are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmKnotsErrorDetail {
    /// The returned status code, or zero on success.
    pub code: i32,
    /// Validity bits for numeric fields; currently always zero.
    pub set: u32,
    /// Expected integer, valid only with `RM_KNOTS_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Found integer, valid only with `RM_KNOTS_DETAIL_FOUND`.
    pub found: u64,
    /// Index, valid only with `RM_KNOTS_DETAIL_INDEX`.
    pub index: u64,
    /// Expected real value, valid only with `RM_KNOTS_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Found real value, valid only with `RM_KNOTS_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core field name as NUL-terminated UTF-8, at most 31 bytes.
    pub field: [c_char; 32],
    /// Core reason as NUL-terminated UTF-8, at most 127 bytes.
    pub reason: [c_char; 128],
}

/// A small error carried until the final C boundary write.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

fn copy_text(text: &str, out: &mut [c_char]) {
    let mut len = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    out.fill(0);
    for (dst, byte) in out.iter_mut().zip(text.bytes().take(len)) {
        *dst = c_char::from_ne_bytes([byte]);
    }
}

impl Fault {
    /// Expand this fault into caller-owned detail, with zero numeric fields.
    #[must_use]
    pub fn detail(&self) -> RmKnotsErrorDetail {
        let mut out = RmKnotsErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut out.field);
        copy_text(self.reason, &mut out.reason);
        out
    }
}

/// Preserve a core error's field and reason with its C argument status code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

/// Attribute a struct build error to its C argument, retaining the core field.
#[must_use]
pub fn fault_at(e: &Error, position: usize) -> Fault {
    let mut fault = fault_of(e, &[]);
    if matches!(e, Error::InvalidInput { .. }) {
        fault.code += i32::try_from(position)
            .ok()
            .and_then(|p| p.checked_add(1))
            .and_then(|p| p.checked_mul(256))
            .unwrap_or(0);
    }
    fault
}

// Called only at the C boundary, after unwinding has been caught.
fn finish(result: Result<(), Fault>, detail: *mut RmKnotsErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the C caller promises a distinct aligned writable detail pointer, or null.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}

/// A fixed-size C planar diagram.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmKnotsPd {
    /// Number of crossings in use.
    pub count: u32,
    /// Crossings `[a, b, c, d]` accepted by `PdCode::new`.
    pub crossings: [[u8; 4]; 64],
    /// Output signs, +1 or -1, then zeros; ignored on input.
    pub signs: [i8; 64],
}
/// A fixed-size C braid word.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmKnotsBraid {
    /// Number of strands.
    pub strands: u32,
    /// Number of letters in use.
    pub len: u32,
    /// Signed generator indices.
    pub letters: [i8; 64],
}

/// Encode a core error, with an optional argument position.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            RM_KNOTS_INVALID_INPUT
                + inputs
                    .iter()
                    .position(|input| input == name)
                    .and_then(|k| i32::try_from(k).ok())
                    .and_then(|k| k.checked_add(1))
                    .and_then(|k| k.checked_mul(256))
                    .unwrap_or(0)
        }
        Error::NoValue { .. } => RM_KNOTS_NO_VALUE,
        _ => RM_KNOTS_UNKNOWN_ERROR,
    }
}
/// Build the core diagram, ignoring input signs.
///
/// # Errors
/// Returns invalid input if the count or crossings are invalid.
pub fn pd_code(p: &RmKnotsPd) -> Result<PdCode, Error> {
    let bad = Error::InvalidInput {
        name: "crossings",
        reason: "more than MAX_CROSSINGS crossings",
    };
    let count = usize::try_from(p.count).map_err(|_| bad)?;
    PdCode::new(p.crossings.get(..count).ok_or(bad)?)
}
/// Convert a core diagram, filling unused entries with zeros.
#[must_use]
pub fn pd_of(pd: &PdCode) -> RmKnotsPd {
    let mut out = RmKnotsPd {
        count: u32::try_from(pd.crossing_count()).unwrap_or(0),
        crossings: [[0; 4]; 64],
        signs: [0; 64],
    };
    for (dst, src) in out.crossings.iter_mut().zip(pd.crossings()) {
        *dst = *src;
    }
    for (i, dst) in out.signs.iter_mut().take(pd.crossing_count()).enumerate() {
        *dst = if pd.sign(i) == Some(1) { 1 } else { -1 };
    }
    out
}
/// Build the core braid word.
///
/// # Errors
/// Returns invalid input if the strands, length or letters are invalid.
pub fn braid_word(b: &RmKnotsBraid) -> Result<BraidWord, Error> {
    let bad = Error::InvalidInput {
        name: "letters",
        reason: "more than MAX_LETTERS letters",
    };
    let len = usize::try_from(b.len).map_err(|_| bad)?;
    let strands = usize::try_from(b.strands).map_err(|_| Error::InvalidInput {
        name: "strands",
        reason: "more than MAX_STRANDS strands",
    })?;
    BraidWord::new(strands, b.letters.get(..len).ok_or(bad)?)
}
/// Convert a core braid, filling unused letters with zeros.
#[must_use]
pub fn braid_of(b: &BraidWord) -> RmKnotsBraid {
    let mut out = RmKnotsBraid {
        strands: u32::try_from(b.strands()).unwrap_or(0),
        len: u32::try_from(b.len()).unwrap_or(0),
        letters: [0; 64],
    };
    for (dst, src) in out.letters.iter_mut().zip(b.letters()) {
        *dst = *src;
    }
    out
}
/// Extract the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static NUL-terminated kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_error_kind_name(code: i32) -> *const c_char {
    match rm_knots_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the static NUL-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_knots_version() -> *const c_char {
    static VERSION: [u8; ricemath_knots::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_knots::VERSION.len() + 1];
        let mut source = ricemath_knots::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut bytes;
        while let (Some((dst, tail)), Some((src, rest))) =
            (target.split_first_mut(), source.split_first())
        {
            *dst = *src;
            target = tail;
            source = rest;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

fn value<I, C, O>(
    input: &I,
    build: impl FnOnce(&I) -> Result<C, Error>,
    run: impl FnOnce(&C) -> Result<O, Error>,
    names: &[&str],
) -> Result<O, Fault> {
    guarded(|| {
        let core = build(input).map_err(|e| fault_at(&e, 0))?;
        run(&core).map_err(|e| fault_of(&e, names))
    })
}

fn guarded<T>(work: impl FnOnce() -> Result<T, Fault>) -> Result<T, Fault> {
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(work)).map_err(|_| Fault {
            code: RM_KNOTS_PANIC,
            field: "",
            reason: "the library had an internal error",
        })?;
    #[cfg(not(feature = "std"))]
    let result = work();
    result
}

macro_rules! boundary {
    ($doc:literal, $name:ident, $input:ident: $ty:ty, $build:path, [$($arg:ident),*], $run:expr; $out:ty) => {
        boundary!($doc, $name, $input: $ty, $build, [$($arg),*], $run; $out, write_output);
    };
    ($doc:literal, $name:ident, $input:ident: $ty:ty, $build:path, [$($arg:ident),*], $run:expr; $out:ty, $write:path) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each input and output pointer must be null or valid and aligned for its type.
        /// The output must be writable and must not overlap an input.
        /// `detail` is null or aligned and valid for writing one struct, and must not
        /// overlap another argument (not checked). Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($input: *const $ty, $($arg: usize,)* out: *mut $out, detail: *mut RmKnotsErrorDetail) -> i32 {
            let result = (|| {
                if $input.is_null() {
                    return Err(Fault { code: RM_KNOTS_NULL_POINTER + 256, field: stringify!($input), reason: "the pointer is null" });
                }
                let names = &[stringify!($input), $(stringify!($arg)),*];
                if out.is_null() {
                    return Err(Fault { code: RM_KNOTS_NULL_POINTER + 256 * (i32::try_from(names.len()).unwrap_or(0) + 1), field: "out", reason: "the pointer is null" });
                }
                // SAFETY: the caller supplies a valid aligned input; null was checked above.
                let input = unsafe { $input.read() };
                let v = value(&input, $build, $run, names)?;
                // SAFETY: the caller supplies a distinct writable aligned output; null was checked.
                unsafe { $write(&v, out); }
                Ok(())
            })();
            finish(result, detail)
        }
    };
}
macro_rules! pd_value {
    ($doc:literal, $name:ident, $core:path, $pd:ident; $out:ty) => {
        boundary!($doc, $name, $pd: RmKnotsPd, pd_code, [], |p| Ok(<$out>::from($core(p))); $out);
    };
}
macro_rules! pd_indices {
    ($doc:literal, $name:ident, $core:path, $pd:ident, $i:ident, $j:ident; $out:ty) => {
        boundary!($doc, $name, $pd: RmKnotsPd, pd_code, [$i, $j], |p| $core(p, $i, $j); $out);
    };
}
macro_rules! pd_image {
    ($doc:literal, $name:ident, $core:path, $pd:ident; $out:ty) => {
        boundary!($doc, $name, $pd: RmKnotsPd, pd_code, [], |p| Ok(pd_of(&$core(p))); $out);
    };
}
macro_rules! braid_image {
    ($doc:literal, $name:ident, $core:path, $b:ident; $out:ty) => {
        boundary!($doc, $name, $b: RmKnotsBraid, braid_word, [], |b| $core(b).map(|p| pd_of(&p)); $out);
    };
}
macro_rules! braid_value {
    ($doc:literal, $name:ident, $core:path, $b:ident; $out:ty) => {
        boundary!($doc, $name, $b: RmKnotsBraid, braid_word, [], |b| Ok($core(b)); $out);
    };
}
macro_rules! result_value {
    ($doc:literal, $name:ident, $input:ident: $ty:ty, $build:path, $core:path, $convert:expr; $out:ty) => {
        boundary!($doc, $name, $input: $ty, $build, [], |p| $core(p).map($convert); $out);
    };
}
macro_rules! extra_boundary {
    ($doc:literal, $name:ident, ($($arg:ident: $ty:ty),*), [$($ptr:ident: $position:literal),*], $work:expr, |$v:ident| $write:block) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Pointers must be null or aligned and valid for their declared types.
        /// Outputs must be writable and distinct from each other and the inputs.
        /// `detail` may be null; otherwise it is aligned, writable and distinct from
        /// every other argument. Use one detail struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* detail: *mut RmKnotsErrorDetail) -> i32 {
            let result = (|| {
                $(if $ptr.is_null() {
                    return Err(Fault { code: RM_KNOTS_NULL_POINTER + 256 * ($position + 1), field: stringify!($ptr), reason: "the pointer is null" });
                })*
                let $v = guarded($work)?;
                $write
                Ok(())
            })();
            finish(result, detail)
        }
    };
}
macro_rules! braid_pair {
    ($doc:literal, $name:ident, $core:path, $convert:expr) => {
        extra_boundary!($doc, $name, (a: *const RmKnotsBraid, b: *const RmKnotsBraid, out: *mut i32), [a: 0, b: 1, out: 2], || {
            // SAFETY: the caller guarantees a valid aligned input; null was checked.
            let a = unsafe { a.read() };
            // SAFETY: the caller guarantees a valid aligned input; null was checked.
            let b = unsafe { b.read() };
            let a = braid_word(&a).map_err(|e| fault_at(&e, 0))?;
            let b = braid_word(&b).map_err(|e| fault_at(&e, 1))?;
            $core(&a, &b).map($convert).map_err(|e| fault_of(&e, &["a", "b"]))
        }, |v| {
            // SAFETY: out is nonnull and the caller guarantees a distinct writable output.
            unsafe { out.write(v); }
        });
    };
}
macro_rules! fox_count {
    ($doc:literal, $name:ident) => {
        extra_boundary!($doc, $name, (pd: *const RmKnotsPd, p: u32, out_lo: *mut u64, out_hi: *mut u64), [pd: 0, out_lo: 2, out_hi: 3], || {
            // SAFETY: the caller guarantees a valid aligned input; null was checked.
            let input = unsafe { pd.read() };
            let pd = pd_code(&input).map_err(|e| fault_at(&e, 0))?;
            ricemath_knots::fox_coloring_count(&pd, p).map_err(|e| fault_of(&e, &["pd", "p"]))
        }, |v| {
            let mask = u128::from(u64::MAX);
            // SAFETY: out_lo is nonnull and the caller guarantees a distinct writable output.
            unsafe { out_lo.write(u64::try_from(v & mask).unwrap_or(0)); }
            // SAFETY: out_hi is nonnull and the caller guarantees a distinct writable output.
            unsafe { out_hi.write(u64::try_from(v >> 64).unwrap_or(0)); }
        });
    };
}
fn ordering_of(order: core::cmp::Ordering) -> i32 {
    match order {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Equal => 0,
        core::cmp::Ordering::Greater => 1,
    }
}
result_value!("Alexander polynomial in t; knots up to `MAX_ALEXANDER_CROSSINGS` crossings.", rm_knots_alexander_polynomial, pd: RmKnotsPd, pd_code, ricemath_knots::alexander_polynomial, |p| laurent_of(&p); RmKnotsLaurent);
result_value!("Conway polynomial in z; knots up to `MAX_ALEXANDER_CROSSINGS` crossings.", rm_knots_conway_polynomial, pd: RmKnotsPd, pd_code, ricemath_knots::conway_polynomial, |p| laurent_of(&p); RmKnotsLaurent);
result_value!("Knot determinant; knots up to `MAX_ALEXANDER_CROSSINGS` crossings.", rm_knots_knot_determinant, pd: RmKnotsPd, pd_code, ricemath_knots::knot_determinant, core::convert::identity; u64);
result_value!("Kauffman bracket in A; up to `MAX_BRACKET_CROSSINGS` crossings.", rm_knots_kauffman_bracket, pd: RmKnotsPd, pd_code, ricemath_knots::kauffman_bracket, |p| laurent_of(&p); RmKnotsLaurent);
result_value!("Jones polynomial in t^(1/2); up to `MAX_BRACKET_CROSSINGS` crossings.", rm_knots_jones_polynomial, pd: RmKnotsPd, pd_code, ricemath_knots::jones_polynomial, |p| laurent_of(&p); RmKnotsLaurent);
pd_value!("Test nonconstant 3-colourability; up to `MAX_CROSSINGS` crossings.", rm_knots_is_tricolorable, ricemath_knots::is_tricolorable, pd; i32);
result_value!("Handle-reduced braid; at most `MAX_WORK_LETTERS` work letters and `MAX_LETTERS` output letters.", rm_knots_handle_reduce, b: RmKnotsBraid, braid_word, ricemath_knots::handle_reduce, |b| braid_of(&b); RmKnotsBraid);
result_value!("Test braid identity; at most `MAX_WORK_LETTERS` work letters.", rm_knots_is_trivial_braid, b: RmKnotsBraid, braid_word, ricemath_knots::is_trivial_braid, i32::from; i32);
braid_pair!(
    "Test braid equality; at most `MAX_WORK_LETTERS` work letters.",
    rm_knots_braids_equal,
    ricemath_knots::braids_equal,
    i32::from
);
braid_pair!(
    "Dehornoy order as -1, 0, 1; at most `MAX_WORK_LETTERS` work letters.",
    rm_knots_sigma_compare,
    ricemath_knots::sigma_compare,
    ordering_of
);
fox_count!(
    "Fox colourings modulo prime p below 2^16, split into low and high 64 bits; up to `MAX_CROSSINGS` crossings.",
    rm_knots_fox_coloring_count
);
boundary!("HOMFLY-PT polynomial in v and z; up to `MAX_HOMFLY_CROSSINGS` crossings.", rm_knots_homfly_polynomial, pd: RmKnotsPd, pd_code, [], ricemath_knots::homfly_polynomial; RmKnotsPoly2, write_poly2);
pd_value!("Count the components.", rm_knots_component_count, ricemath_knots::diagram::component_count, pd; usize);
pd_value!("The writhe: the sum of the crossing signs.", rm_knots_writhe, ricemath_knots::diagram::writhe, pd; i32);
pd_indices!("The linking number of two components.", rm_knots_linking_number, ricemath_knots::diagram::linking_number, pd, i, j; i32);
pd_image!("Mirror the diagram.", rm_knots_mirror, ricemath_knots::moves::mirror, pd; RmKnotsPd);
pd_value!("Count the Seifert circles.", rm_knots_seifert_circle_count, ricemath_knots::moves::seifert_circle_count, pd; usize);
pd_value!("Test whether the diagram is alternating.", rm_knots_is_alternating, ricemath_knots::moves::is_alternating, pd; i32);
braid_image!("Close the braid.", rm_knots_braid_closure, ricemath_knots::braids::braid_closure, b; RmKnotsPd);
braid_value!("Sum the braid exponents.", rm_knots_exponent_sum, ricemath_knots::braids::exponent_sum, b; i32);

result_value!("Arf invariant of a knot.", rm_knots_arf_invariant, pd: RmKnotsPd, pd_code, ricemath_knots::alexander::arf_invariant, i32::from; i32);
/// Fox colourings modulo n, split into low and high 64 bits.
///
/// # Safety
/// Pointers are null or aligned and valid; outputs and detail are writable and distinct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_knots_fox_coloring_count_mod(
    pd: *const RmKnotsPd,
    n: u32,
    out_lo: *mut u64,
    out_hi: *mut u64,
    detail: *mut RmKnotsErrorDetail,
) -> i32 {
    let result = (|| {
        for (null, position, field) in [
            (pd.is_null(), 0, "pd"),
            (out_lo.is_null(), 2, "out_lo"),
            (out_hi.is_null(), 3, "out_hi"),
        ] {
            if null {
                return Err(Fault {
                    code: 3 + 256 * (position + 1),
                    field,
                    reason: "the pointer is null",
                });
            }
        }
        let v = guarded(|| {
            // SAFETY: null was checked and the caller guarantees aligned valid input.
            let input = unsafe { pd.read() };
            let pd = pd_code(&input).map_err(|e| fault_at(&e, 0))?;
            ricemath_knots::colorings::fox_coloring_count_mod(&pd, n)
                .map_err(|e| fault_of(&e, &["pd", "n"]))
        })?;
        // SAFETY: both outputs were checked and are distinct aligned writable pointers.
        unsafe {
            out_lo.write(u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0));
        }
        // SAFETY: out_hi was checked and is a distinct aligned writable pointer.
        unsafe {
            out_hi.write(u64::try_from(v >> 64).unwrap_or(0));
        }
        Ok(())
    })();
    finish(result, detail)
}
/// Test nonconstant colouring modulo n.
///
/// # Safety
/// Pointers are null or aligned and valid; outputs and detail are writable and distinct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_knots_is_fox_colorable(
    pd: *const RmKnotsPd,
    n: u32,
    out: *mut i32,
    detail: *mut RmKnotsErrorDetail,
) -> i32 {
    let result = (|| {
        for (null, position, field) in [(pd.is_null(), 0, "pd"), (out.is_null(), 2, "out")] {
            if null {
                return Err(Fault {
                    code: 3 + 256 * (position + 1),
                    field,
                    reason: "the pointer is null",
                });
            }
        }
        let v = guarded(|| {
            // SAFETY: null was checked and the caller guarantees aligned valid input.
            let input = unsafe { pd.read() };
            let pd = pd_code(&input).map_err(|e| fault_at(&e, 0))?;
            ricemath_knots::colorings::is_fox_colorable(&pd, n)
                .map(i32::from)
                .map_err(|e| fault_of(&e, &["pd", "n"]))
        })?;
        // SAFETY: out was checked and the caller guarantees a distinct writable pointer.
        unsafe {
            out.write(v);
        }
        Ok(())
    })();
    finish(result, detail)
}
/// Burau matrix, row-major, with capacity Laurent entries and a written count.
///
/// # Safety
/// Pointers are null or aligned and valid; out holds capacity writable entries.
/// Workspace holds 33280 writable u64 words, aligned for `LaurentPoly` (at most 8 bytes).
/// All outputs, workspace and detail are distinct from each other and the input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_knots_burau_matrix(
    b: *const RmKnotsBraid,
    workspace: *mut u64,
    capacity: usize,
    out: *mut RmKnotsLaurent,
    written: *mut usize,
    detail: *mut RmKnotsErrorDetail,
) -> i32 {
    let result = (|| {
        for (null, position, field) in [
            (b.is_null(), 0, "b"),
            (workspace.is_null(), 1, "workspace"),
            (out.is_null(), 3, "out"),
            (written.is_null(), 4, "written"),
        ] {
            if null {
                return Err(Fault {
                    code: 3 + 256 * (position + 1),
                    field,
                    reason: "the pointer is null",
                });
            }
        }
        let count = guarded(|| {
            // SAFETY: b was checked and the caller guarantees a valid aligned input.
            let input = unsafe { b.read() };
            let b = braid_word(&input).map_err(|e| fault_at(&e, 0))?;
            let count = b.strands() * b.strands();
            if capacity < count {
                return Err(fault_at(
                    &Error::InvalidInput {
                        name: "out",
                        reason: "the matrix needs strands squared entries",
                    },
                    3,
                ));
            }
            let matrix = workspace.cast::<LaurentPoly>();
            for i in 0..count {
                // SAFETY: workspace holds 33280 u64 words, enough for 256 core entries.
                let entry = unsafe { matrix.add(i) };
                // SAFETY: entry is aligned and writable; LaurentPoly has no destructor.
                unsafe {
                    entry.write(LaurentPoly::zero());
                }
            }
            // SAFETY: initialized count entries above, with exclusive caller-owned storage.
            let matrix = unsafe { core::slice::from_raw_parts_mut(matrix, count) };
            ricemath_knots::dehornoy::burau_matrix(&b, matrix)
                .map_err(|e| fault_of(&e, &["b", "out"]))?;
            for (i, entry) in matrix.iter().enumerate() {
                // SAFETY: capacity was checked and out is a distinct writable array.
                let dst = unsafe { out.add(i) };
                // SAFETY: dst is an aligned writable output entry.
                unsafe {
                    dst.write(laurent_of(entry));
                }
            }
            Ok(count)
        })?;
        // SAFETY: written was checked and is a distinct aligned writable pointer.
        unsafe {
            written.write(count);
        }
        Ok(())
    })();
    finish(result, detail)
}
pd_value!("Circles of the all-A state.", rm_knots_all_a_state_circles, ricemath_knots::bracket::all_a_state_circles, pd; usize);
pd_value!("Circles of the all-B state.", rm_knots_all_b_state_circles, ricemath_knots::bracket::all_b_state_circles, pd; usize);
pd_value!("Test plus-adequacy of the diagram.", rm_knots_is_plus_adequate, ricemath_knots::bracket::is_plus_adequate, pd; i32);
pd_value!("Test minus-adequacy of the diagram.", rm_knots_is_minus_adequate, ricemath_knots::bracket::is_minus_adequate, pd; i32);
result_value!("Lower bound of the braid index; up to `MAX_HOMFLY_CROSSINGS` crossings.", rm_knots_braid_index_lower_bound, pd: RmKnotsPd, pd_code, ricemath_knots::homfly::braid_index_lower_bound, core::convert::identity; usize);
pd_value!("Count the Reidemeister I kinks.", rm_knots_kink_count, ricemath_knots::moves::kink_count, pd; usize);
/// Remove every kink; write the diagram and the count of dropped circles.
///
/// # Safety
/// Pointers are null or aligned and valid; outputs and detail are writable and distinct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_knots_remove_kinks(
    pd: *const RmKnotsPd,
    out: *mut RmKnotsPd,
    out_circles: *mut usize,
    detail: *mut RmKnotsErrorDetail,
) -> i32 {
    let result = (|| {
        for (null, position, field) in [
            (pd.is_null(), 0, "pd"),
            (out.is_null(), 1, "out"),
            (out_circles.is_null(), 2, "out_circles"),
        ] {
            if null {
                return Err(Fault {
                    code: 3 + 256 * (position + 1),
                    field,
                    reason: "the pointer is null",
                });
            }
        }
        let (image, circles) = guarded(|| {
            // SAFETY: null was checked and the caller guarantees aligned valid input.
            let input = unsafe { pd.read() };
            let pd = pd_code(&input).map_err(|e| fault_at(&e, 0))?;
            ricemath_knots::moves::remove_kinks(&pd).map_err(|e| fault_of(&e, &["pd"]))
        })?;
        // SAFETY: out was checked and is a distinct aligned writable pointer.
        unsafe {
            out.write(pd_of(&image));
        }
        // SAFETY: out_circles was checked and is a distinct aligned writable pointer.
        unsafe {
            out_circles.write(circles);
        }
        Ok(())
    })();
    finish(result, detail)
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    macro_rules! call {
        ($f:ident($($arg:expr),*)) => {{
            // SAFETY: test arguments are null or distinct aligned live values of the declared types.
            unsafe { $f($($arg),*, ptr::null_mut()) }
        }};
    }
    macro_rules! detail_call {
        ($f:ident($($arg:expr),*)) => {{
            // SAFETY: test pointers are null or distinct aligned live values, including details.
            unsafe { $f($($arg),*) }
        }};
    }
    fn diagram(crossings: &[[u8; 4]]) -> RmKnotsPd { pd_of(&PdCode::new(crossings).unwrap()) }
    fn trefoil() -> RmKnotsPd { diagram(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]) }
    #[test] fn pd_functions_equal_core() {
        for p in [trefoil(), diagram(&[[3, 2, 4, 1], [2, 3, 1, 4]]), diagram(&[])] {
            let core = pd_code(&p).unwrap();
            let (mut n, mut v, mut image) = (999, 999, p);
            assert_eq!(call!(rm_knots_component_count(&raw const p, &raw mut n)), 0); assert_eq!(n, ricemath_knots::component_count(&core));
            assert_eq!(call!(rm_knots_writhe(&raw const p, &raw mut v)), 0); assert_eq!(v, ricemath_knots::writhe(&core));
            assert_eq!(call!(rm_knots_seifert_circle_count(&raw const p, &raw mut n)), 0); assert_eq!(n, ricemath_knots::seifert_circle_count(&core));
            assert_eq!(call!(rm_knots_is_alternating(&raw const p, &raw mut v)), 0);
            assert_eq!(v, i32::from(ricemath_knots::is_alternating(&core)));
            assert_eq!(call!(rm_knots_mirror(&raw const p, &raw mut image)), 0);
            assert_eq!(image, pd_of(&ricemath_knots::mirror(&core)));
            assert_eq!(pd_code(&image).unwrap(), ricemath_knots::mirror(&core));
            let expected = ricemath_knots::linking_number(&core, 0, 1);
            let status = call!(rm_knots_linking_number(&raw const p, 0, 1, &raw mut v));
            match expected {
                Ok(x) => { assert_eq!(status, 0); assert_eq!(v, x); }
                Err(e) => assert_eq!(status, error_code(&e, &["pd", "i", "j"])),
            }
            assert!(image.signs.iter().skip(core.crossing_count()).all(|s| *s == 0));
        }
    }
    #[test] fn trefoil_outputs() {
        let t = trefoil(); let mut mirrored = t;
        assert_eq!(call!(rm_knots_mirror(&raw const t, &raw mut mirrored)), 0);
        assert_eq!(mirrored.crossings.get(..3).unwrap(), &[[1, 4, 2, 5], [5, 2, 6, 3], [3, 6, 4, 1]]);
        assert_eq!(mirrored.signs.get(..3).unwrap(), &[-1, -1, -1]);
        let (mut v, mut n) = (0, 0);
        assert_eq!(call!(rm_knots_writhe(&raw const t, &raw mut v)), 0); assert_eq!(v, 3);
        assert_eq!(call!(rm_knots_component_count(&raw const t, &raw mut n)), 0); assert_eq!(n, 1);
        assert_eq!(call!(rm_knots_seifert_circle_count(&raw const t, &raw mut n)), 0); assert_eq!(n, 2);
        assert_eq!(call!(rm_knots_is_alternating(&raw const t, &raw mut v)), 0); assert_eq!(v, 1);
        let mut ignored_signs = t; ignored_signs.signs = [99; 64];
        assert_eq!(pd_code(&ignored_signs), pd_code(&t));
    }
    #[test] fn braid_functions_equal_core() {
        let word = BraidWord::new(2, &[1, 1, 1]).unwrap();
        let b = braid_of(&word); assert_eq!(braid_word(&b), Ok(word));
        let (mut p, mut sum) = (diagram(&[]), 999);
        assert_eq!(call!(rm_knots_braid_closure(&raw const b, &raw mut p)), 0);
        assert_eq!(call!(rm_knots_exponent_sum(&raw const b, &raw mut sum)), 0);
        assert_eq!(p, trefoil()); assert_eq!(p.signs.get(..3).unwrap(), &[1, 1, 1]);
        assert_eq!(p, pd_of(&ricemath_knots::braid_closure(&word).unwrap()));
        assert_eq!(sum, ricemath_knots::exponent_sum(&word)); assert_eq!(sum, 3);
    }
    #[test] fn errors_preserve_outputs() {
        let t = trefoil(); let mut marker = 12345;
        macro_rules! error {
            ($f:ident($($arg:expr),*), $expected:expr) => {
                assert_eq!(call!($f($($arg),*)), $expected);
                assert_eq!(marker, 12345);
            };
        }
        let mut invalid = t; invalid.count = 65;
        error!(rm_knots_writhe(&raw const invalid, &raw mut marker), 257);
        invalid.count = 1; invalid.crossings[0] = [1, 1, 2, 3];
        error!(rm_knots_writhe(&raw const invalid, &raw mut marker), 257);
        error!(rm_knots_linking_number(&raw const t, 0, 1, &raw mut marker), 769);
        error!(rm_knots_linking_number(&raw const t, 5, 0, &raw mut marker), 513);
        error!(rm_knots_writhe(ptr::null(), &raw mut marker), 259);
        error!(rm_knots_writhe(&raw const t, ptr::null_mut()), 515);
        error!(rm_knots_linking_number(&raw const t, 0, 1, ptr::null_mut()), 1027);
        error!(rm_knots_writhe(&raw const invalid, ptr::null_mut()), 515);
    }
    #[test] fn braid_errors_preserve_outputs() {
        let t = trefoil(); let mut marker = 12345;
        let valid = braid_of(&BraidWord::new(2, &[1]).unwrap());
        let mut zero = valid; zero.letters[0] = 0;
        for b in [RmKnotsBraid { strands: 1, ..valid }, zero, RmKnotsBraid { len: 65, ..valid }] {
            assert_eq!(call!(rm_knots_exponent_sum(&raw const b, &raw mut marker)), 257);
            assert_eq!(marker, 12345);
            let mut p = t;
            assert_eq!(call!(rm_knots_braid_closure(&raw const b, &raw mut p)), 257);
            assert_eq!(p, t);
        }
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "unknown", reason: "r" }, &["pd"]), 1);
    }
    #[test] fn metadata_and_layouts() {
        assert_eq!(usize::try_from(RM_KNOTS_MAX_CROSSINGS).unwrap(), ricemath_knots::MAX_CROSSINGS);
        assert_eq!(usize::try_from(RM_KNOTS_MAX_LETTERS).unwrap(), ricemath_knots::MAX_LETTERS);
        assert_eq!(usize::try_from(RM_KNOTS_MAX_STRANDS).unwrap(), ricemath_knots::MAX_STRANDS);
        assert_eq!(size_of::<RmKnotsPd>(), 324); assert_eq!(offset_of!(RmKnotsPd, crossings), 4);
        assert_eq!(offset_of!(RmKnotsPd, signs), 260); assert_eq!(size_of::<RmKnotsBraid>(), 72);
        assert_eq!(offset_of!(RmKnotsBraid, len), 4); assert_eq!(offset_of!(RmKnotsBraid, letters), 8);
        assert_eq!(rm_knots_error_kind(769), 1);
        for (code, expected) in [c"ok", c"invalid_input", c"no_value", c"null_pointer", c"panic", c"unknown_error", c"unknown"].into_iter().enumerate() {
            let code = if code == 6 { 99 } else { i32::try_from(code).unwrap() };
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_knots_error_kind_name(code)) }, expected);
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_knots_version()) }.to_str().unwrap(), ricemath_knots::VERSION);
    }
    #[cfg(feature = "std")]
    #[test] fn panic_is_status() {
        let result: Result<(), Fault> = value(&(), |()| Ok(()), |()| panic!("test core panic"), &[]);
        let mut d = dirty_detail();
        assert_eq!(finish(result, &raw mut d), RM_KNOTS_PANIC);
        check_detail(&d, 4, "", "the library had an internal error");
    }
    fn dirty_detail() -> RmKnotsErrorDetail {
        RmKnotsErrorDetail { code: -99, set: 31, expected: 1, found: 2, index: 3,
            expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] }
    }
    fn text(bytes: &[c_char]) -> ([u8; 128], usize) {
        let mut out = [0; 128]; let mut len = 0;
        for (dst, src) in out.iter_mut().zip(bytes).take_while(|(_, b)| **b != 0) {
            *dst = u8::from_ne_bytes(src.to_ne_bytes()); len += 1;
        }
        core::str::from_utf8(out.get(..len).unwrap()).unwrap(); (out, len)
    }
    fn check_detail(d: &RmKnotsErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code); assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!((d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0));
        let (f, n) = text(&d.field); assert_eq!(f.get(..n).unwrap(), field.as_bytes());
        let (r, n) = text(&d.reason); assert_eq!(r.get(..n).unwrap(), reason.as_bytes());
        assert!(d.field.iter().skip(field.len()).all(|b| *b == 0));
        assert!(d.reason.iter().skip(reason.len()).all(|b| *b == 0));
    }
    #[test] fn detail_layout() {
        assert_eq!(size_of::<RmKnotsErrorDetail>(), 208);
        assert_eq!([offset_of!(RmKnotsErrorDetail, code), offset_of!(RmKnotsErrorDetail, set),
            offset_of!(RmKnotsErrorDetail, expected), offset_of!(RmKnotsErrorDetail, found),
            offset_of!(RmKnotsErrorDetail, index), offset_of!(RmKnotsErrorDetail, expected_value),
            offset_of!(RmKnotsErrorDetail, found_value), offset_of!(RmKnotsErrorDetail, field),
            offset_of!(RmKnotsErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_KNOTS_DETAIL_EXPECTED, RM_KNOTS_DETAIL_FOUND, RM_KNOTS_DETAIL_INDEX,
            RM_KNOTS_DETAIL_EXPECTED_VALUE, RM_KNOTS_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }
    fn failed_call(case: usize, d: *mut RmKnotsErrorDetail) {
        let t = trefoil(); let mut bad = t; bad.count = 1;
        *bad.crossings.first_mut().unwrap() = [1, 1, 2, 3];
        let b = RmKnotsBraid { strands: 1, len: 0, letters: [0; 64] };
        let mut out = 12345; let mut image = t;
        let code = match case {
            0 => detail_call!(rm_knots_writhe(&raw const bad, &raw mut out, d)),
            1 => detail_call!(rm_knots_linking_number(&raw const t, 0, 1, &raw mut out, d)),
            2 => detail_call!(rm_knots_braid_closure(&raw const b, &raw mut image, d)),
            _ => detail_call!(rm_knots_linking_number(&raw const t, 0, 1, ptr::null_mut(), d)),
        };
        assert_eq!(code, [257, 769, 257, 1027].get(case).copied().unwrap());
        assert_eq!(out, 12345); assert_eq!(image, t);
    }
    fn expected_detail(case: usize, d: &RmKnotsErrorDetail) {
        let (code, field, reason) = match case {
            0 => (257, "crossings", "a label is outside 1..=2n"),
            1 => (769, "j", "must be below the component count and differ from i"),
            2 => (257, "strands", "must be in 2..=MAX_STRANDS"),
            _ => (1027, "out", "the pointer is null"),
        };
        check_detail(d, code, field, reason);
    }
    #[test] fn error_details_and_optional_pointer() {
        for case in 0..4 {
            let mut d = dirty_detail(); failed_call(case, &raw mut d); expected_detail(case, &d);
            failed_call(case, ptr::null_mut());
            let t = trefoil(); let mut out = 99;
            assert_eq!(detail_call!(rm_knots_writhe(&raw const t, &raw mut out, &raw mut d)), 0);
            check_detail(&d, 0, "", "");
        }
        let mut d = dirty_detail(); let mut out = 99;
        assert_eq!(detail_call!(rm_knots_writhe(ptr::null(), &raw mut out, &raw mut d)), 259);
        check_detail(&d, 259, "pd", "the pointer is null"); assert_eq!(out, 99);
    }
    #[test] fn fault_mapping_and_text_boundaries() {
        for (name, code) in [("i", 513), ("x", 1)] {
            let e = Error::InvalidInput { name, reason: "bad" };
            check_detail(&fault_of(&e, &["pd", "i", "j", "out"]).detail(), code, name, "bad");
        }
        let reason = "the result or an intermediate value does not fit the integer type";
        check_detail(&fault_of(&Error::NoValue { reason }, &[]).detail(), 2, "", reason);
        let e = Error::InvalidInput { name: "letters", reason: "bad" };
        check_detail(&fault_at(&e, 1).detail(), 513, "letters", "bad");
        for (source, expected) in [("1234567890123456789012345678901", "1234567890123456789012345678901"),
            ("12345678901234567890123456789012", "1234567890123456789012345678901"),
            ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"),
            ("123456789012345678901234567890é", "123456789012345678901234567890")] {
            let f = Fault { code: 1, field: source, reason: source };
            check_detail(&f.detail(), 1, expected, source);
        }
        let long = "éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé";
        let mut dest = [0; 128]; copy_text(long, &mut dest);
        assert_eq!(text(&dest).1, 126); assert!(dest.iter().skip(126).all(|b| *b == 0));
    }
    #[cfg(feature = "std")]
    #[test] fn concurrent_details_are_independent() {
        let threads: Vec<_> = (0..4).map(|case| std::thread::spawn(move || {
            let mut d = dirty_detail(); failed_call(case, &raw mut d); expected_detail(case, &d);
        })).collect();
        for thread in threads { thread.join().unwrap(); }
    }

    fn check_laurent(out: &RmKnotsLaurent, p: &LaurentPoly) {
        assert_eq!(out.low, p.low_exponent().unwrap_or(0));
        assert_eq!(usize::try_from(out.len).unwrap(), p.coefficients().len());
        for (k, c) in out.coeffs.iter().enumerate() {
            assert_eq!(*c, p.coefficient(out.low + i32::try_from(k).unwrap()));
        }
    }
    #[test] fn polynomial_layouts_and_constants() {
        use ricemath_knots::{LAURENT_TERMS, POLY2_V_MIN, POLY2_V_MAX, POLY2_Z_MIN, POLY2_Z_MAX};
        assert_eq!(usize::try_from(RM_KNOTS_LAURENT_TERMS).unwrap(), LAURENT_TERMS);
        assert_eq!((RM_KNOTS_POLY2_V_MIN, RM_KNOTS_POLY2_V_MAX), (POLY2_V_MIN, POLY2_V_MAX));
        assert_eq!((RM_KNOTS_POLY2_Z_MIN, RM_KNOTS_POLY2_Z_MAX), (POLY2_Z_MIN, POLY2_Z_MAX));
        assert_eq!(size_of::<RmKnotsLaurent>(), 1032); assert_eq!(offset_of!(RmKnotsLaurent, len), 4);
        assert_eq!(offset_of!(RmKnotsLaurent, coeffs), 8); assert_eq!(size_of::<RmKnotsPoly2>(), 16384);
        let zero = laurent_of(&LaurentPoly::zero()); check_laurent(&zero, &LaurentPoly::zero());
        assert_eq!((zero.low, zero.len), (0, 0));
    }
    fn polynomial_result(status: i32, out: &RmKnotsLaurent, expected: &Result<LaurentPoly, Error>, initial: &RmKnotsLaurent) {
        match expected {
            Ok(v) => { assert_eq!(status, 0); check_laurent(out, v); },
            Err(e) => { assert_eq!(status, error_code(e, &["pd"])); assert_eq!(out, initial); }
        }
    }
    #[test] fn remaining_diagram_functions_equal_core() {
        for p in [trefoil(), diagram(&[[3, 2, 4, 1], [2, 3, 1, 4]]), diagram(&[])] {
            let core = pd_code(&p).unwrap();
            let initial = laurent_of(&LaurentPoly::monomial(99, -7)); let mut out = initial;
            macro_rules! polynomial {
                ($f:ident, $core:ident) => {
                    let expected = ricemath_knots::$core(&core);
                    let status = call!($f(&raw const p, &raw mut out));
                    polynomial_result(status, &out, &expected, &initial);
                    out = initial;
                };
            }
            polynomial!(rm_knots_alexander_polynomial, alexander_polynomial);
            polynomial!(rm_knots_conway_polynomial, conway_polynomial);
            polynomial!(rm_knots_kauffman_bracket, kauffman_bracket);
            polynomial!(rm_knots_jones_polynomial, jones_polynomial);
            assert_eq!(out, initial);
            let mut det = 99;
            let status = call!(rm_knots_knot_determinant(&raw const p, &raw mut det));
            match ricemath_knots::knot_determinant(&core) {
                Ok(v) => { assert_eq!(status, 0); assert_eq!(det, v); },
                Err(e) => { assert_eq!(status, error_code(&e, &["pd"])); assert_eq!(det, 99); }
            }
            let (mut lo, mut hi, mut tri) = (99, 99, 99);
            assert_eq!(call!(rm_knots_fox_coloring_count(&raw const p, 3, &raw mut lo, &raw mut hi)), 0);
            assert_eq!(u128::from(lo) | (u128::from(hi) << 64), ricemath_knots::fox_coloring_count(&core, 3).unwrap());
            assert_eq!(call!(rm_knots_is_tricolorable(&raw const p, &raw mut tri)), 0);
            assert_eq!(tri, i32::from(ricemath_knots::is_tricolorable(&core)));
            let mut two = RmKnotsPoly2 { coeffs: [[99; 32]; 64] };
            assert_eq!(call!(rm_knots_homfly_polynomial(&raw const p, &raw mut two)), 0);
            let expected = ricemath_knots::homfly_polynomial(&core).unwrap();
            for (a, row) in (-32..=31).zip(two.coeffs.iter()) {
                for (b, c) in (-12..=19).zip(row) { assert_eq!(*c, expected.coefficient(a, b)); }
            }
        }
    }
    #[test] fn coloring_count_uses_both_halves() {
        let word = BraidWord::new(16, &[1, 1, 3, 3, 5, 5, 7, 7, 9, 9, 11, 11, 13, 13, 15, 15]).unwrap();
        let core = ricemath_knots::braid_closure(&word).unwrap(); let pd = pd_of(&core);
        let (mut lo, mut hi) = (0, 0);
        assert_eq!(call!(rm_knots_fox_coloring_count(&raw const pd, 65521, &raw mut lo, &raw mut hi)), 0);
        assert_ne!(hi, 0);
        assert_eq!(u128::from(lo) | (u128::from(hi) << 64), ricemath_knots::fox_coloring_count(&core, 65521).unwrap());
    }
    #[test] fn remaining_trefoil_values() {
        let t = trefoil(); let mut out = laurent_of(&LaurentPoly::zero());
        assert_eq!(call!(rm_knots_alexander_polynomial(&raw const t, &raw mut out)), 0);
        assert_eq!(out.low, -1); assert_eq!(out.len, 3); assert_eq!(out.coeffs.get(..3).unwrap(), &[1, -1, 1]);
        assert_eq!(call!(rm_knots_conway_polynomial(&raw const t, &raw mut out)), 0);
        assert_eq!(out.low, 0); assert_eq!(out.len, 3); assert_eq!(out.coeffs.get(..3).unwrap(), &[1, 0, 1]);
        let (mut det, mut lo, mut hi, mut tri) = (0, 0, 99, 0);
        assert_eq!(call!(rm_knots_knot_determinant(&raw const t, &raw mut det)), 0); assert_eq!(det, 3);
        assert_eq!(call!(rm_knots_fox_coloring_count(&raw const t, 3, &raw mut lo, &raw mut hi)), 0);
        assert_eq!((lo, hi), (9, 0));
        assert_eq!(call!(rm_knots_is_tricolorable(&raw const t, &raw mut tri)), 0); assert_eq!(tri, 1);
    }
    #[test] fn dehornoy_functions_equal_core() {
        for (n, letters) in [(2, &[1, 1, 1][..]), (3, &[1, -1][..]), (3, &[1, 2, 1, -2, -1, -2][..])] {
            let core = BraidWord::new(n, letters).unwrap(); let b = braid_of(&core);
            let (mut reduced, mut trivial, mut equal, mut order) = (b, 99, 99, 99);
            assert_eq!(call!(rm_knots_handle_reduce(&raw const b, &raw mut reduced)), 0);
            assert_eq!(reduced, braid_of(&ricemath_knots::handle_reduce(&core).unwrap()));
            assert_eq!(call!(rm_knots_is_trivial_braid(&raw const b, &raw mut trivial)), 0);
            assert_eq!(trivial, i32::from(ricemath_knots::is_trivial_braid(&core).unwrap()));
            if n == 3 { assert_eq!(reduced.len, 0); assert_eq!(trivial, 1); }
            for other in [core, BraidWord::new(n, &[]).unwrap(), BraidWord::new(n, &[1]).unwrap()] {
                let a = braid_of(&other);
                assert_eq!(call!(rm_knots_braids_equal(&raw const a, &raw const b, &raw mut equal)), 0);
                assert_eq!(equal, i32::from(ricemath_knots::braids_equal(&other, &core).unwrap()));
                assert_eq!(call!(rm_knots_sigma_compare(&raw const a, &raw const b, &raw mut order)), 0);
                assert_eq!(order, ordering_of(ricemath_knots::sigma_compare(&other, &core).unwrap()));
            }
        }
        let a = braid_of(&BraidWord::new(2, &[1]).unwrap()); let b = braid_of(&BraidWord::new(2, &[]).unwrap()); let mut out = 99;
        assert_eq!(call!(rm_knots_sigma_compare(&raw const a, &raw const b, &raw mut out)), 0);
        assert_eq!(out, ordering_of(ricemath_knots::sigma_compare(&braid_word(&a).unwrap(), &braid_word(&b).unwrap()).unwrap()));
    }
    #[test] fn new_errors_details_and_nulls() {
        let t = trefoil(); let a = braid_of(&BraidWord::new(2, &[1]).unwrap());
        let bad = RmKnotsBraid { strands: 1, ..a };
        for detail in [true, false] {
            let mut d = dirty_detail(); let dp = if detail { &raw mut d } else { ptr::null_mut() };
            let (mut lo, mut hi, mut out) = (123, 456, 789);
            assert_eq!(detail_call!(rm_knots_fox_coloring_count(&raw const t, 0, &raw mut lo, &raw mut hi, dp)), 513);
            if detail { check_detail(&d, 513, "p", "must be a prime below 2^16"); }
            assert_eq!(detail_call!(rm_knots_braids_equal(&raw const a, &raw const bad, &raw mut out, dp)), 513);
            if detail { check_detail(&d, 513, "strands", "must be in 2..=MAX_STRANDS"); }
            assert_eq!(detail_call!(rm_knots_fox_coloring_count(&raw const t, 3, &raw mut lo, ptr::null_mut(), dp)), 1027);
            if detail { check_detail(&d, 1027, "out_hi", "the pointer is null"); }
            assert_eq!((lo, hi, out), (123, 456, 789));
        }
    }
    #[test] fn new_core_errors_preserve_outputs() {
        let a = braid_of(&BraidWord::new(2, &[1]).unwrap());
        let bad = RmKnotsBraid { strands: 1, ..a }; let different = RmKnotsBraid { strands: 3, ..a };
        let mut out = 789;
        for b in [bad, different] {
            for code in [call!(rm_knots_braids_equal(&raw const a, &raw const b, &raw mut out)), call!(rm_knots_sigma_compare(&raw const a, &raw const b, &raw mut out))] { assert_eq!(code, 513); }
            assert_eq!(out, 789);
        }
        let big = pd_of(&ricemath_knots::braid_closure(&BraidWord::new(2, &[1; 21]).unwrap()).unwrap());
        let mut poly = laurent_of(&LaurentPoly::one()); let before = poly;
        assert_eq!(call!(rm_knots_alexander_polynomial(&raw const big, &raw mut poly)), 257); assert_eq!(poly, before);
        let mut two = RmKnotsPoly2 { coeffs: [[99; 32]; 64] };
        assert_eq!(call!(rm_knots_homfly_polynomial(&raw const big, &raw mut two)), 257); assert!(two.coeffs.iter().flatten().all(|c| *c == 99));
    }
    #[test] fn new_null_pointer_codes() {
        let t = trefoil(); let a = braid_of(&BraidWord::new(2, &[1]).unwrap());
        macro_rules! null_single { ($f:ident, $p:expr) => { assert_eq!(call!($f($p, ptr::null_mut())), 515); assert_eq!(call!($f(ptr::null(), ptr::null_mut())), 259); }; }
        null_single!(rm_knots_alexander_polynomial, &raw const t); null_single!(rm_knots_conway_polynomial, &raw const t);
        null_single!(rm_knots_knot_determinant, &raw const t); null_single!(rm_knots_kauffman_bracket, &raw const t);
        null_single!(rm_knots_jones_polynomial, &raw const t); null_single!(rm_knots_homfly_polynomial, &raw const t);
        null_single!(rm_knots_is_tricolorable, &raw const t); null_single!(rm_knots_handle_reduce, &raw const a); null_single!(rm_knots_is_trivial_braid, &raw const a);
    }
    #[test] fn pair_and_count_null_pointer_codes() {
        let t = trefoil(); let a = braid_of(&BraidWord::new(2, &[1]).unwrap()); let mut out = 789;
        for code in [call!(rm_knots_braids_equal(ptr::null(), &raw const a, &raw mut out)), call!(rm_knots_sigma_compare(ptr::null(), &raw const a, &raw mut out))] { assert_eq!(code, 259); }
        for code in [call!(rm_knots_braids_equal(&raw const a, ptr::null(), &raw mut out)), call!(rm_knots_sigma_compare(&raw const a, ptr::null(), &raw mut out))] { assert_eq!(code, 515); }
        for code in [call!(rm_knots_braids_equal(&raw const a, &raw const a, ptr::null_mut())), call!(rm_knots_sigma_compare(&raw const a, &raw const a, ptr::null_mut()))] { assert_eq!(code, 771); }
        let mut lo = 123;
        assert_eq!(call!(rm_knots_fox_coloring_count(&raw const t, 3, ptr::null_mut(), &raw mut lo)), 771);
        assert_eq!(call!(rm_knots_fox_coloring_count(ptr::null(), 3, &raw mut lo, ptr::null_mut())), 259);
        assert_eq!(lo, 123); assert_eq!(out, 789);
    }

}
