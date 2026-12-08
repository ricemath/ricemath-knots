//! The functions of the core module `ricemath_knots::diagram`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{pd_code, pd_rows, run, uint32};

/// Count the components.
#[pyfunction]
#[pyo3(signature = (pd))]
fn component_count<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<usize> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::component_count(&pd))
    })?;
    Ok(v)
}

/// The writhe: the sum of the crossing signs.
#[pyfunction]
#[pyo3(signature = (pd))]
fn writhe<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<i32> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        Ok(ricemath_knots::writhe(&pd))
    })?;
    Ok(v)
}

/// The linking number of two components.
#[pyfunction]
#[pyo3(signature = (pd, i, j))]
fn linking_number<'py>(
    py: Python<'py>,
    pd: &Bound<'py, PyAny>,
    i: &Bound<'_, PyAny>,
    j: &Bound<'_, PyAny>,
) -> PyResult<i32> {
    let rows = pd_rows(pd)?;
    let i = uint32(i)?;
    let j = uint32(j)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::linking_number(
            &pd,
            usize::try_from(i).unwrap_or(usize::MAX),
            usize::try_from(j).unwrap_or(usize::MAX),
        )
        .map_err(|e| Fault::of(&e, &["pd", "i", "j"]))
    })?;
    Ok(v)
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(component_count, module)?)?;
    module.add_function(wrap_pyfunction!(writhe, module)?)?;
    module.add_function(wrap_pyfunction!(linking_number, module)?)?;
    Ok(())
}
