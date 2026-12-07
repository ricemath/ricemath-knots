//! The functions of the core module `ricemath_knots::moves`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{pd as pd_out, pd_code, pd_rows, run};

/// Mirror the diagram.
#[pyfunction]
#[pyo3(signature = (pd))]
fn mirror<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::mirror(&pd))
    })?;
    pd_out(py, &v)
}

/// Count the Seifert circles.
#[pyfunction]
#[pyo3(signature = (pd))]
fn seifert_circle_count<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<usize> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::seifert_circle_count(&pd))
    })?;
    Ok(v)
}

/// Test whether the diagram is alternating.
#[pyfunction]
#[pyo3(signature = (pd))]
fn is_alternating<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<bool> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::is_alternating(&pd))
    })?;
    Ok(v)
}

/// Count the Reidemeister I kinks.
#[pyfunction]
#[pyo3(signature = (pd))]
fn kink_count<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<usize> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::kink_count(&pd))
    })?;
    Ok(v)
}

/// Remove every kink; return the diagram and the count of dropped circles.
#[pyfunction]
#[pyo3(signature = (pd))]
fn remove_kinks<'py>(
    py: Python<'py>,
    pd: &Bound<'py, PyAny>,
) -> PyResult<(Bound<'py, PyAny>, usize)> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::remove_kinks(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    Ok((pd_out(py, &v.0)?, v.1))
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(mirror, module)?)?;
    module.add_function(wrap_pyfunction!(seifert_circle_count, module)?)?;
    module.add_function(wrap_pyfunction!(is_alternating, module)?)?;
    module.add_function(wrap_pyfunction!(kink_count, module)?)?;
    module.add_function(wrap_pyfunction!(remove_kinks, module)?)?;
    Ok(())
}
