//! The functions of the core module `ricemath_knots::braids`, with the names, parameter names
//! and results of the ctypes layer.

use pyo3::prelude::*;

use crate::Fault;
use crate::convert::{braid_parts, braid_word, pd, run};

/// Close the braid.
#[pyfunction]
#[pyo3(signature = (b))]
fn braid_closure<'py>(py: Python<'py>, b: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let parts = braid_parts(b)?;
    let v = run(py, move || {
        let b = braid_word(&parts, 0)?;
        ricemath_knots::braid_closure(&b).map_err(|e| Fault::of(&e, &["b"]))
    })?;
    pd(py, &v)
}

/// Sum the braid exponents.
#[pyfunction]
#[pyo3(signature = (b))]
fn exponent_sum<'py>(py: Python<'py>, b: &Bound<'py, PyAny>) -> PyResult<i32> {
    let parts = braid_parts(b)?;
    let v = run(py, move || {
        let b = braid_word(&parts, 0)?;
        Ok(ricemath_knots::exponent_sum(&b))
    })?;
    Ok(v)
}

/// Add the functions of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(braid_closure, module)?)?;
    module.add_function(wrap_pyfunction!(exponent_sum, module)?)?;
    Ok(())
}
