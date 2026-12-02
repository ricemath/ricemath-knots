#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};

    fn diagram(crossings: &[[u8; 4]]) -> RmKnotsPd {
        pd_of(&PdCode::new(crossings).unwrap())
    }
    fn trefoil() -> RmKnotsPd {
        diagram(&[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]])
    }
    #[test]
    fn pd_functions_equal_core() {
        for p in [trefoil(), diagram(&[[3, 2, 4, 1], [2, 3, 1, 4]]), diagram(&[])] {
            let core = pd_code(&p).unwrap();
            let (mut n, mut v, mut image) = (999, 999, p);
            // SAFETY: all pointers refer to distinct aligned live values.
            unsafe {
                assert_eq!(rm_knots_component_count(&p, &mut n), 0);
                assert_eq!(n, ricemath_knots::component_count(&core));
                assert_eq!(rm_knots_writhe(&p, &mut v), 0);
                assert_eq!(v, ricemath_knots::writhe(&core));
                assert_eq!(rm_knots_seifert_circle_count(&p, &mut n), 0);
                assert_eq!(n, ricemath_knots::seifert_circle_count(&core));
                assert_eq!(rm_knots_is_alternating(&p, &mut v), 0);
                assert_eq!(v, i32::from(ricemath_knots::is_alternating(&core)));
                assert_eq!(rm_knots_mirror(&p, &mut image), 0);
                assert_eq!(image, pd_of(&ricemath_knots::mirror(&core)));
                assert_eq!(pd_code(&image).unwrap(), ricemath_knots::mirror(&core));
                let expected = ricemath_knots::linking_number(&core, 0, 1);
                let code = rm_knots_linking_number(&p, 0, 1, &mut v);
                match expected {
                    Ok(x) => { assert_eq!(code, 0); assert_eq!(v, x); }
                    Err(e) => assert_eq!(code, error_code(&e, &["pd", "i", "j"])),
                }
            }
            assert!(image.signs.iter().skip(core.crossing_count()).all(|s| *s == 0));
        }
    }
    #[test]
    fn braid_functions_equal_core() {
        let word = BraidWord::new(2, &[1, 1, 1]).unwrap();
        let b = braid_of(&word);
        assert_eq!(braid_word(&b), Ok(word));
        let (mut p, mut sum) = (diagram(&[]), 999);
        // SAFETY: inputs and outputs are distinct aligned live values.
        unsafe {
            assert_eq!(rm_knots_braid_closure(&b, &mut p), 0);
            assert_eq!(rm_knots_exponent_sum(&b, &mut sum), 0);
        }
        assert_eq!(p, trefoil());
        assert_eq!(p, pd_of(&ricemath_knots::braid_closure(&word).unwrap()));
        assert_eq!(sum, ricemath_knots::exponent_sum(&word));
    }
    #[test]
    fn errors_preserve_outputs() {
        let t = trefoil();
        let mut marker = 12345;
        let mut oversized = t;
        oversized.count = 65;
        for p in [oversized, RmKnotsPd { signs: [0; 64], ..diagram(&[]) }, t] {
            if p.count == 0 { continue; }
            if p.count == 65 {
                // SAFETY: pointers refer to distinct live values.
                assert_eq!(unsafe { rm_knots_writhe(&p, &mut marker) }, 257);
            }
        }
        let mut invalid = t;
        invalid.count = 1;
        invalid.crossings[0] = [1, 1, 2, 3];
        // SAFETY: pointers refer to distinct live values, or are null.
        unsafe {
            assert_eq!(rm_knots_writhe(&invalid, &mut marker), 257);
            assert_eq!(rm_knots_linking_number(&t, 0, 1, &mut marker), 769);
            assert_eq!(rm_knots_linking_number(&t, 5, 0, &mut marker), 513);
            assert_eq!(rm_knots_writhe(ptr::null(), &mut marker), 259);
            assert_eq!(rm_knots_writhe(&t, ptr::null_mut()), 515);
            assert_eq!(rm_knots_linking_number(&t, 0, 1, ptr::null_mut()), 1027);
        }
        assert_eq!(marker, 12345);
        let valid = braid_of(&BraidWord::new(2, &[1]).unwrap());
        let mut zero = valid;
        zero.letters[0] = 0;
        for b in [RmKnotsBraid { strands: 1, ..valid }, zero, RmKnotsBraid { len: 65, ..valid }] {
            // SAFETY: pointers refer to distinct aligned live values.
            assert_eq!(unsafe { rm_knots_exponent_sum(&b, &mut marker) }, 257);
            assert_eq!(marker, 12345);
        }
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "unknown", reason: "r" }, &["pd"]), 1);
    }
    #[test]
    fn metadata_and_layouts() {
        assert_eq!(usize::try_from(RM_KNOTS_MAX_CROSSINGS).unwrap(), ricemath_knots::MAX_CROSSINGS);
        assert_eq!(usize::try_from(RM_KNOTS_MAX_LETTERS).unwrap(), ricemath_knots::MAX_LETTERS);
        assert_eq!(usize::try_from(RM_KNOTS_MAX_STRANDS).unwrap(), ricemath_knots::MAX_STRANDS);
        assert_eq!(size_of::<RmKnotsPd>(), 324);
        assert_eq!(offset_of!(RmKnotsPd, crossings), 4);
        assert_eq!(offset_of!(RmKnotsPd, signs), 260);
        assert_eq!(size_of::<RmKnotsBraid>(), 72);
        assert_eq!(offset_of!(RmKnotsBraid, len), 4);
        assert_eq!(offset_of!(RmKnotsBraid, letters), 8);
        assert_eq!(rm_knots_error_kind(769), 1);
        for (code, expected) in [c"ok", c"invalid_input", c"no_value", c"null_pointer", c"panic", c"unknown_error", c"unknown"].into_iter().enumerate() {
            let code = if code == 6 { 99 } else { i32::try_from(code).unwrap() };
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_knots_error_kind_name(code)) }, expected);
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_knots_version()) }.to_str().unwrap(), ricemath_knots::VERSION);
    }
}
