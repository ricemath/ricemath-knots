//! The functions of the core module `ricemath_knots::dehornoy`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{braid, braid_parts, braid_word, laurent, ordering, run};

/// Handle-reduced braid.
#[pyfunction]
#[pyo3(signature = (b))]
fn handle_reduce<'py>(py: Python<'py>, b: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let parts = braid_parts(b)?;
    let v = run(py, move || {
        let b = braid_word(&parts, 0)?;
        ricemath_knots::handle_reduce(&b).map_err(|e| Fault::of(&e, &["b"]))
    })?;
    braid(py, &v)
}

/// Test braid identity.
#[pyfunction]
#[pyo3(signature = (b))]
fn is_trivial_braid<'py>(py: Python<'py>, b: &Bound<'py, PyAny>) -> PyResult<bool> {
    let parts = braid_parts(b)?;
    let v = run(py, move || {
        let b = braid_word(&parts, 0)?;
        ricemath_knots::is_trivial_braid(&b).map_err(|e| Fault::of(&e, &["b"]))
    })?;
    Ok(v)
}

/// Test braid equality.
#[pyfunction]
#[pyo3(signature = (a, b))]
fn braids_equal<'py>(
    py: Python<'py>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<bool> {
    let (a, b) = (braid_parts(a)?, braid_parts(b)?);
    let v = run(py, move || {
        let (a, b) = (braid_word(&a, 0)?, braid_word(&b, 1)?);
        ricemath_knots::braids_equal(&a, &b).map_err(|e| Fault::of(&e, &["a", "b"]))
    })?;
    Ok(v)
}

/// Dehornoy order as an `Ordering`.
#[pyfunction]
#[pyo3(signature = (a, b))]
fn sigma_compare<'py>(
    py: Python<'py>,
    a: &Bound<'py, PyAny>,
    b: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (a, b) = (braid_parts(a)?, braid_parts(b)?);
    let v = run(py, move || {
        let (a, b) = (braid_word(&a, 0)?, braid_word(&b, 1)?);
        ricemath_knots::sigma_compare(&a, &b).map_err(|e| Fault::of(&e, &["a", "b"]))
    })?;
    ordering(py, v)
}

/// The Burau matrix of a braid, written into the list `out`; return the count of entries.
#[pyfunction]
#[pyo3(signature = (b, out))]
fn burau_matrix(py: Python<'_>, b: &Bound<'_, PyAny>, out: &Bound<'_, PyAny>) -> PyResult<usize> {
    let parts = braid_parts(b)?;
    let capacity = out.len()?;
    let matrix = run(py, move || {
        let b = braid_word(&parts, 0)?;
        let count = b.strands() * b.strands();
        if capacity < count {
            let bad = ricemath_knots::Error::InvalidInput {
                name: "out",
                reason: "the matrix needs strands squared entries",
            };
            return Err(Fault::at(&bad, 3));
        }
        let mut matrix = vec![ricemath_knots::LaurentPoly::zero(); count];
        ricemath_knots::burau_matrix(&b, &mut matrix).map_err(|e| Fault::of(&e, &["b", "out"]))?;
        Ok(matrix)
    })?;
    let entries = matrix
        .iter()
        .map(|entry| laurent(py, entry))
        .collect::<PyResult<Vec<_>>>()?;
    let count = entries.len();
    let slice = pyo3::types::PySlice::new(py, 0, isize::try_from(count).unwrap_or(0), 1);
    out.set_item(slice, entries)?;
    Ok(count)
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(handle_reduce, module)?)?;
    module.add_function(wrap_pyfunction!(is_trivial_braid, module)?)?;
    module.add_function(wrap_pyfunction!(braids_equal, module)?)?;
    module.add_function(wrap_pyfunction!(sigma_compare, module)?)?;
    module.add_function(wrap_pyfunction!(burau_matrix, module)?)?;
    Ok(())
}
