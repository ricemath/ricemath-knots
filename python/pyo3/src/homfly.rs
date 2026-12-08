//! The functions of the core module `ricemath_knots::homfly`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{pd_code, pd_rows, poly2, run};

/// HOMFLY-PT polynomial in v and z.
#[pyfunction]
#[pyo3(signature = (pd))]
fn homfly_polynomial<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::homfly_polynomial(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    poly2(py, &v)
}

/// Lower bound of the braid index.
#[pyfunction]
#[pyo3(signature = (pd))]
fn braid_index_lower_bound<'py>(py: Python<'py>, pd: &Bound<'py, PyAny>) -> PyResult<usize> {
    let rows = pd_rows(pd)?;
    let v = run(py, move || {
        let pd = pd_code(&rows, 0)?;
        ricemath_knots::braid_index_lower_bound(&pd).map_err(|e| Fault::of(&e, &["pd"]))
    })?;
    Ok(v)
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(homfly_polynomial, module)?)?;
    module.add_function(wrap_pyfunction!(braid_index_lower_bound, module)?)?;
    Ok(())
}
