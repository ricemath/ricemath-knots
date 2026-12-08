//! The functions of the core module `ricemath_knots::alexander`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{laurent, pd_code, pd_rows, run};

/// Alexander polynomial in t.
#[pyfunction]
#[pyo3(signature = (pd))]
fn alexander_polynomial<'py>(
    py: Python<'py>,
    pd: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::alexander_polynomial(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    laurent(py, &v)
}

/// Conway polynomial in z.
#[pyfunction]
#[pyo3(signature = (pd))]
fn conway_polynomial<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::conway_polynomial(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    laurent(py, &v)
}

/// Knot determinant.
#[pyfunction]
#[pyo3(signature = (pd))]
fn knot_determinant<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<u64> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::knot_determinant(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    Ok(v)
}

/// Arf invariant of a knot.
#[pyfunction]
#[pyo3(signature = (pd))]
fn arf_invariant<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<u8> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::arf_invariant(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    Ok(v)
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(alexander_polynomial, module)?)?;
    module.add_function(wrap_pyfunction!(conway_polynomial, module)?)?;
    module.add_function(wrap_pyfunction!(knot_determinant, module)?)?;
    module.add_function(wrap_pyfunction!(arf_invariant, module)?)?;
    Ok(())
}
