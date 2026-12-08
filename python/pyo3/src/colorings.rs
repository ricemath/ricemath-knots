//! The functions of the core module `ricemath_knots::colorings`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{pd_code, pd_rows, run, uint32};

/// Fox colourings modulo a prime p.
#[pyfunction]
#[pyo3(signature = (pd, p))]
fn fox_coloring_count<'py>(
    py: Python<'py>,
    pd: &Bound<'py, PyAny>,
    p: &Bound<'_, PyAny>,
) -> PyResult<u128> {
    let rows = pd_rows(pd)?;
    let p = uint32(p)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::fox_coloring_count(&pd, p).map_err(|e| Fault::of(&e, &["pd", "p"]))
    })?;
    Ok(v)
}

/// Test nonconstant 3-colourability.
#[pyfunction]
#[pyo3(signature = (pd))]
fn is_tricolorable<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<bool> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::is_tricolorable(&pd))
    })?;
    Ok(v)
}

/// Fox colourings modulo n.
#[pyfunction]
#[pyo3(signature = (pd, n))]
fn fox_coloring_count_mod<'py>(
    py: Python<'py>,
    pd: &Bound<'py, PyAny>,
    n: &Bound<'_, PyAny>,
) -> PyResult<u128> {
    let rows = pd_rows(pd)?;
    let n = uint32(n)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::fox_coloring_count_mod(&pd, n).map_err(|e| Fault::of(&e, &["pd", "n"]))
    })?;
    Ok(v)
}

/// Test nonconstant Fox n-colourability.
#[pyfunction]
#[pyo3(signature = (pd, n))]
fn is_fox_colorable<'py>(
    py: Python<'py>,
    pd: &Bound<'py, PyAny>,
    n: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    let rows = pd_rows(pd)?;
    let n = uint32(n)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::is_fox_colorable(&pd, n).map_err(|e| Fault::of(&e, &["pd", "n"]))
    })?;
    Ok(v)
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(fox_coloring_count, module)?)?;
    module.add_function(wrap_pyfunction!(is_tricolorable, module)?)?;
    module.add_function(wrap_pyfunction!(fox_coloring_count_mod, module)?)?;
    module.add_function(wrap_pyfunction!(is_fox_colorable, module)?)?;
    Ok(())
}
