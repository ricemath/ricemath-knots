//! The functions of the core module `ricemath_knots::bracket`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{laurent, pd_code, pd_rows, run};

/// Kauffman bracket in A.
#[pyfunction]
#[pyo3(signature = (pd))]
fn kauffman_bracket<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::kauffman_bracket(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    laurent(py, &v)
}

/// Jones polynomial in t^(1/2).
#[pyfunction]
#[pyo3(signature = (pd))]
fn jones_polynomial<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::jones_polynomial(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    laurent(py, &v)
}

/// Circles of the all-A state.
#[pyfunction]
#[pyo3(signature = (pd))]
fn all_a_state_circles<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<usize> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::all_a_state_circles(&pd))
    })?;
    Ok(v)
}

/// Circles of the all-B state.
#[pyfunction]
#[pyo3(signature = (pd))]
fn all_b_state_circles<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<usize> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::all_b_state_circles(&pd))
    })?;
    Ok(v)
}

/// Test plus-adequacy of the diagram.
#[pyfunction]
#[pyo3(signature = (pd))]
fn is_plus_adequate<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<bool> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::is_plus_adequate(&pd))
    })?;
    Ok(v)
}

/// Test minus-adequacy of the diagram.
#[pyfunction]
#[pyo3(signature = (pd))]
fn is_minus_adequate<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<bool> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::is_minus_adequate(&pd))
    })?;
    Ok(v)
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(kauffman_bracket, module)?)?;
    module.add_function(wrap_pyfunction!(jones_polynomial, module)?)?;
    module.add_function(wrap_pyfunction!(all_a_state_circles, module)?)?;
    module.add_function(wrap_pyfunction!(all_b_state_circles, module)?)?;
    module.add_function(wrap_pyfunction!(is_plus_adequate, module)?)?;
    module.add_function(wrap_pyfunction!(is_minus_adequate, module)?)?;
    Ok(())
}
