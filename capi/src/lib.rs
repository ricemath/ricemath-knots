//! A thin C layer over `ricemath-knots`, with no state or allocation.
//! Status is kind + 256 * (argument position + 1); success is zero.
//! Outputs are written once on success and left untouched on error. Strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_knots::{BraidWord, Error, PdCode};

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
) -> Result<O, i32> {
    let core = build(input).map_err(|e| match e {
        Error::InvalidInput { .. } => RM_KNOTS_INVALID_INPUT + 256,
        _ => error_code(&e, names),
    })?;
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| run(&core)))
        .map_err(|_| RM_KNOTS_PANIC)?;
    #[cfg(not(feature = "std"))]
    let result = run(&core);
    result.map_err(|e| error_code(&e, names))
}
macro_rules! boundary {
    ($doc:literal, $name:ident, $input:ident: $ty:ty, $build:path, [$($arg:ident),*], $run:expr; $out:ty) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each pointer must be null or valid and aligned for its type. The output
        /// must be writable and must not overlap an input.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($input: *const $ty, $($arg: usize,)* out: *mut $out) -> i32 {
            if $input.is_null() { return RM_KNOTS_NULL_POINTER + 256; }
            let names = &[stringify!($input), $(stringify!($arg)),*];
            if out.is_null() { return RM_KNOTS_NULL_POINTER + 256 * (i32::try_from(names.len()).unwrap_or(0) + 1); }
            // SAFETY: the caller supplies a valid aligned input; null was checked above.
            let input = unsafe { $input.read() };
            match value(&input, $build, $run, names) {
                Ok(v) => {
                    // SAFETY: the caller supplies a distinct writable aligned output; null was checked.
                    unsafe { out.write(v); }
                    RM_KNOTS_OK
                }
                Err(code) => code,
            }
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
pd_value!("Count the components.", rm_knots_component_count, ricemath_knots::diagram::component_count, pd; usize);
pd_value!("The writhe: the sum of the crossing signs.", rm_knots_writhe, ricemath_knots::diagram::writhe, pd; i32);
pd_indices!("The linking number of two components.", rm_knots_linking_number, ricemath_knots::diagram::linking_number, pd, i, j; i32);
pd_image!("Mirror the diagram.", rm_knots_mirror, ricemath_knots::moves::mirror, pd; RmKnotsPd);
pd_value!("Count the Seifert circles.", rm_knots_seifert_circle_count, ricemath_knots::moves::seifert_circle_count, pd; usize);
pd_value!("Test whether the diagram is alternating.", rm_knots_is_alternating, ricemath_knots::moves::is_alternating, pd; i32);
braid_image!("Close the braid.", rm_knots_braid_closure, ricemath_knots::braids::braid_closure, b; RmKnotsPd);
braid_value!("Sum the braid exponents.", rm_knots_exponent_sum, ricemath_knots::braids::exponent_sum, b; i32);

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    macro_rules! call {
        ($f:ident($($arg:expr),*)) => {{
            // SAFETY: test arguments are null or distinct aligned live values of the declared types.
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
        let result: Result<(), i32> = value(&(), |()| Ok(()), |()| panic!("test core panic"), &[]);
        assert_eq!(result, Err(RM_KNOTS_PANIC));
    }
}
