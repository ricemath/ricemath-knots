//! The pyo3 extension module `pyrmknots._native_pyo3`.
//!
//! The module defines the exception classes of `pyrmknots._errors` (the ctypes layer) with the
//! same names, bases, fields and status numbers, and maps each Rust error to the class that the
//! ctypes layer raises for the same C status.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_knots::Error;

/// The dotted name of the module.
const MODULE: &str = "pyrmknots._native_pyo3";

/// A failure of a call through the module: a core error, or a failure that the C library
/// reports with its own status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    /// An error of the core crate.
    Core(Error),
    /// A required argument is missing (C status 3, `null_pointer`).
    NullPointer {
        /// The name of the argument.
        name: &'static str,
    },
    /// The core call panicked (C status 4, `panic`).
    Panic,
    /// An unknown or future error (C status 5, `unknown_error`).
    Unknown,
}

/// One exception class: name, base class names, C status (0 for the base class), C kind name
/// (as `rm_knots_error_kind_name` gives it) and doc.
type ClassSpec = (
    &'static str,
    &'static [&'static str],
    i32,
    &'static str,
    &'static str,
);

/// The exception classes of `python/pyrmknots/_errors.py`, base class first.
#[rustfmt::skip]
const CLASSES: [ClassSpec; 6] = [
    ("KnotsError", &["Exception"], 0, "ok", "A C status and its caller-owned detail record."),
    ("InvalidInputError", &["KnotsError", "ValueError"], 1, "invalid_input", "An input violates the core contract."),
    ("NoValueError", &["KnotsError", "ArithmeticError"], 2, "no_value", "The result exceeds the core capacity."),
    ("NullPointerError", &["KnotsError"], 3, "null_pointer", "A required C pointer is null."),
    ("PanicError", &["KnotsError"], 4, "panic", "The core call panicked."),
    ("UnknownError", &["KnotsError"], 5, "unknown_error", "An unknown or future C error occurred."),
];

/// The C status kind, the field name and the reason of a fault, as the C library reports them.
fn status_of(fault: &Fault) -> (i32, &'static str, &'static str) {
    match fault {
        Fault::Core(Error::InvalidInput { name, reason }) => (1, name, reason),
        Fault::Core(Error::NoValue { reason }) => (2, "", reason),
        Fault::NullPointer { name } => (3, name, "the pointer is null"),
        Fault::Panic => (4, "", "the core call panicked"),
        Fault::Core(_) | Fault::Unknown => (5, "", ""),
    }
}

/// The class spec that the ctypes layer raises for a nonzero C status kind.
fn spec_of(kind: i32) -> ClassSpec {
    let found = CLASSES.iter().skip(1).find(|spec| spec.2 == kind);
    found.copied().unwrap_or(CLASSES[5])
}

/// Map a Rust error to an instance of the class that the ctypes layer raises for the same C
/// status, with the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
fn to_py_err(py: Python<'_>, fault: &Fault) -> PyErr {
    let build = || -> PyResult<PyErr> {
        let (kind, name, reason) = status_of(fault);
        let (class_name, _, _, kind_name, _) = spec_of(kind);
        let class = py.import(MODULE)?.getattr(class_name)?;
        let error = class.call1((format!("{kind_name} ({name}): {reason}"),))?;
        for (field, value) in [("kind_name", kind_name), ("name", name), ("reason", reason)] {
            error.setattr(field, value)?;
        }
        error.setattr("status", kind)?;
        error.setattr("kind", kind)?;
        error.setattr("position", py.None())?;
        Ok(PyErr::from_value(error))
    };
    build().unwrap_or_else(|error| error)
}

/// A sample Rust error for a C status kind; the tests raise it through [`to_py_err`].
fn sample_fault(kind: i32) -> Fault {
    match kind {
        1 => Fault::Core(Error::InvalidInput {
            name: "pd",
            reason: "sample",
        }),
        2 => Fault::Core(Error::NoValue { reason: "sample" }),
        3 => Fault::NullPointer { name: "pd" },
        4 => Fault::Panic,
        _ => Fault::Unknown,
    }
}

/// Raise the sample Rust error of a C status kind through the error map (a test hook).
#[pyfunction]
fn raise_status(py: Python<'_>, kind: i32) -> PyResult<()> {
    Err(to_py_err(py, &sample_fault(kind)))
}

/// The module `pyrmknots._native_pyo3`: the exception classes, `ABI3_MINIMUM` and the test hook.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let builtins = py.import("builtins")?;
    for (name, bases, status, _, doc) in CLASSES {
        let mut base_classes = Vec::with_capacity(bases.len());
        for base in bases {
            let class = module.getattr(*base).or_else(|_| builtins.getattr(*base))?;
            base_classes.push(class.cast_into::<PyType>()?);
        }
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", MODULE)?;
        namespace.set_item("__doc__", doc)?;
        if status != 0 {
            namespace.set_item("STATUS", status)?;
        }
        let bases = PyTuple::new(py, base_classes)?;
        module.add(
            name,
            builtins.getattr("type")?.call1((name, bases, namespace))?,
        )?;
    }
    module.add("ABI3_MINIMUM", (3, 11))?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)
}

#[cfg(test)]
mod tests {
    use super::{sample_fault, spec_of, status_of};

    #[test]
    fn each_rust_error_maps_to_the_class_of_its_c_status() {
        let names = [
            "InvalidInputError",
            "NoValueError",
            "NullPointerError",
            "PanicError",
        ];
        for (kind, name) in (1..=4).zip(names) {
            assert_eq!(spec_of(status_of(&sample_fault(kind)).0).0, name);
        }
        assert_eq!(spec_of(status_of(&sample_fault(9)).0).0, "UnknownError");
        assert_eq!(spec_of(99).0, "UnknownError");
        assert_eq!(status_of(&sample_fault(1)), (1, "pd", "sample"));
    }
}
