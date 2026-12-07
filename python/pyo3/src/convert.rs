//! Conversions between Python values and core values, with the input rules of the ctypes layer.

use core::panic::AssertUnwindSafe;

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyTuple};
use ricemath_knots::{BraidWord, Error, LaurentPoly, PdCode, Poly2};

use crate::{Fault, to_py_err};

/// The message of a crossing row that is not four uint8 labels (as in `pyrmknots._types`).
const CROSSINGS_MESSAGE: &str = "crossings require four uint8 labels each";

/// The module of the result types.
const TYPES: &str = "pyrmknots._types";

/// Run pure core work without the GIL; a panic becomes the C panic fault.
pub(crate) fn run<T: Send>(
    py: Python<'_>,
    work: impl FnOnce() -> Result<T, Fault> + Send,
) -> PyResult<T> {
    py.detach(|| std::panic::catch_unwind(AssertUnwindSafe(work)).unwrap_or(Err(Fault::PANIC)))
        .map_err(|fault| to_py_err(py, &fault))
}

/// The crossing rows of a PD code, a row sequence or a flat uint8 buffer.
pub(crate) fn pd_rows(value: &Bound<'_, PyAny>) -> PyResult<Vec<[u8; 4]>> {
    let py = value.py();
    let source = if value.hasattr("crossings")? {
        value.getattr("crossings")?
    } else {
        value.clone()
    };
    let memoryview = py.import("builtins")?.getattr("memoryview")?;
    match memoryview.call1((&source,)) {
        Ok(view) => {
            let format: String = view.getattr("format")?.extract()?;
            let ndim: usize = view.getattr("ndim")?.extract()?;
            let contiguous: bool = view.getattr("c_contiguous")?.extract()?;
            if format != "B" || ndim != 1 || !contiguous || view.len()? % 4 != 0 {
                return Err(PyValueError::new_err(CROSSINGS_MESSAGE));
            }
            let data = PyBuffer::<u8>::get(&view)?.to_vec(py)?;
            Ok(data
                .chunks_exact(4)
                .map(|row| {
                    let mut out = [0; 4];
                    out.copy_from_slice(row);
                    out
                })
                .collect())
        }
        Err(error) if error.is_instance_of::<PyTypeError>(py) => sequence_rows(&source),
        Err(error) => Err(error),
    }
}

/// The crossing rows of a sequence of four-label rows.
fn sequence_rows(source: &Bound<'_, PyAny>) -> PyResult<Vec<[u8; 4]>> {
    let rows: Vec<Bound<'_, PyAny>> = source.try_iter()?.collect::<PyResult<_>>()?;
    let mut out = Vec::with_capacity(rows.len());
    let mut bad = false;
    for row in &rows {
        let mut labels = [0; 4];
        if row.len()? == 4 {
            for (dst, item) in labels.iter_mut().zip(row.try_iter()?) {
                let label: i64 = item?.extract()?;
                match u8::try_from(label) {
                    Ok(label) => *dst = label,
                    Err(_) => bad = true,
                }
            }
        } else {
            bad = true;
        }
        out.push(labels);
    }
    if bad {
        return Err(PyValueError::new_err(CROSSINGS_MESSAGE));
    }
    Ok(out)
}

/// Build the core diagram of argument `position`, as the C library does.
pub(crate) fn pd_code(rows: &[[u8; 4]], position: i32) -> Result<PdCode, Fault> {
    let bad = Error::InvalidInput {
        name: "crossings",
        reason: "more than MAX_CROSSINGS crossings",
    };
    if rows.len() > ricemath_knots::MAX_CROSSINGS {
        return Err(Fault::at(&bad, position));
    }
    PdCode::new(rows).map_err(|error| Fault::at(&error, position))
}

/// The strands and letters of a braid word, with the C integer range checks.
pub(crate) fn braid_parts(value: &Bound<'_, PyAny>) -> PyResult<(u32, Vec<i8>)> {
    let strands = value.getattr("strands")?;
    let letters: Vec<i64> = value
        .getattr("letters")?
        .try_iter()?
        .map(|item| item?.extract())
        .collect::<PyResult<_>>()?;
    let strands: Option<u32> = strands.extract().ok();
    let converted: Option<Vec<i8>> = letters.iter().map(|x| i8::try_from(*x).ok()).collect();
    match (strands, converted) {
        (Some(strands), Some(letters)) => Ok((strands, letters)),
        _ => Err(PyValueError::new_err(
            "braid fields exceed their C integer range",
        )),
    }
}

/// Build the core braid word of argument `position`, as the C library does.
pub(crate) fn braid_word(parts: &(u32, Vec<i8>), position: i32) -> Result<BraidWord, Fault> {
    if parts.1.len() > ricemath_knots::MAX_LETTERS {
        let bad = Error::InvalidInput {
            name: "letters",
            reason: "more than MAX_LETTERS letters",
        };
        return Err(Fault::at(&bad, position));
    }
    let strands = usize::try_from(parts.0).map_err(|_| {
        let bad = Error::InvalidInput {
            name: "strands",
            reason: "more than MAX_STRANDS strands",
        };
        Fault::at(&bad, position)
    })?;
    BraidWord::new(strands, &parts.1).map_err(|error| Fault::at(&error, position))
}

/// A uint32 argument, with the check and message of the ctypes layer.
pub(crate) fn uint32(value: &Bound<'_, PyAny>) -> PyResult<u32> {
    let parsed = if value.is_instance_of::<PyInt>() {
        value.extract::<u32>().ok()
    } else {
        None
    };
    parsed.ok_or_else(|| PyValueError::new_err("modulus requires a uint32 integer"))
}

/// Construct a result type of `pyrmknots._types`.
fn make<'py, A: IntoPyObject<'py, Target = PyTuple>>(
    py: Python<'py>,
    name: &str,
    args: A,
) -> PyResult<Bound<'py, PyAny>> {
    py.import(TYPES)?.getattr(name)?.call1(args)
}

/// A `LaurentPoly` result.
pub(crate) fn laurent<'py>(py: Python<'py>, p: &LaurentPoly) -> PyResult<Bound<'py, PyAny>> {
    let coeffs = PyTuple::new(py, p.coefficients())?;
    make(py, "LaurentPoly", (p.low_exponent().unwrap_or(0), coeffs))
}

/// A `Poly2` result: 64 rows of v exponents, each 32 z exponents.
pub(crate) fn poly2<'py>(py: Python<'py>, p: &Poly2) -> PyResult<Bound<'py, PyAny>> {
    let rows = (ricemath_knots::POLY2_V_MIN..=ricemath_knots::POLY2_V_MAX)
        .map(|v| {
            let row = (ricemath_knots::POLY2_Z_MIN..=ricemath_knots::POLY2_Z_MAX)
                .map(|z| p.coefficient(v, z));
            PyTuple::new(py, row)
        })
        .collect::<PyResult<Vec<_>>>()?;
    make(py, "Poly2", (PyTuple::new(py, rows)?,))
}

/// A `PdCode` result with its crossing signs.
pub(crate) fn pd<'py>(py: Python<'py>, p: &PdCode) -> PyResult<Bound<'py, PyAny>> {
    let rows = p
        .crossings()
        .iter()
        .map(|row| PyTuple::new(py, row))
        .collect::<PyResult<Vec<_>>>()?;
    let signs =
        (0..p.crossing_count()).map(|i| if p.sign(i) == Some(1) { 1_i8 } else { -1_i8 });
    make(py, "PdCode", (PyTuple::new(py, rows)?, PyTuple::new(py, signs)?))
}

/// A `BraidWord` result.
pub(crate) fn braid<'py>(py: Python<'py>, b: &BraidWord) -> PyResult<Bound<'py, PyAny>> {
    make(py, "BraidWord", (b.strands(), PyTuple::new(py, b.letters())?))
}

/// An `Ordering` result.
pub(crate) fn ordering(py: Python<'_>, order: core::cmp::Ordering) -> PyResult<Bound<'_, PyAny>> {
    let value: i32 = match order {
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Equal => 0,
        core::cmp::Ordering::Greater => 1,
    };
    py.import(TYPES)?.getattr("Ordering")?.call1((value,))
}
