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

/// One exception class: name, base class names, C status (`None` for the base class) and doc.
type ClassSpec = (
    &'static str,
    &'static [&'static str],
    Option<i32>,
    &'static str,
);

/// The exception classes of `python/pyrmknots/_errors.py`, base class first.
const CLASSES: [ClassSpec; 6] = [
    (
        "KnotsError",
        &["Exception"],
        None,
        "A C status and its caller-owned detail record.",
    ),
    (
        "InvalidInputError",
        &["KnotsError", "ValueError"],
        Some(1),
        "An input violates the core contract.",
    ),
    (
        "NoValueError",
        &["KnotsError", "ArithmeticError"],
        Some(2),
        "The result exceeds the core capacity.",
    ),
    (
        "NullPointerError",
        &["KnotsError"],
        Some(3),
        "A required C pointer is null.",
    ),
    (
        "PanicError",
        &["KnotsError"],
        Some(4),
        "The core call panicked.",
    ),
    (
        "UnknownError",
        &["KnotsError"],
        Some(5),
        "An unknown or future C error occurred.",
    ),
];

/// The C status kind (the low byte of the status), the field name and the reason of a fault,
/// as the C library reports them.
fn status_of(fault: &Fault) -> (i32, &'static str, &'static str) {
    match fault {
        Fault::Core(Error::InvalidInput { name, reason }) => (1, name, reason),
        Fault::Core(Error::NoValue { reason }) => (2, "", reason),
        Fault::NullPointer { name } => (3, name, "the pointer is null"),
        Fault::Panic => (4, "", "the core call panicked"),
        Fault::Core(_) | Fault::Unknown => (5, "", ""),
    }
}

/// The name of a C status kind, as `rm_knots_error_kind_name` gives it.
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// The exception class name that the ctypes layer raises for a C status kind.
fn class_name(kind: i32) -> &'static str {
    CLASSES
        .iter()
        .find(|spec| spec.2 == Some(kind))
        .map_or("UnknownError", |spec| spec.0)
}

/// Map a Rust error to an instance of the class that the ctypes layer raises for the same C
/// status, with the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
fn to_py_err(py: Python<'_>, fault: &Fault) -> PyErr {
    let build = || -> PyResult<PyErr> {
        let (kind, name, reason) = status_of(fault);
        let kind_name = kind_name(kind);
        let class = py.import(MODULE)?.getattr(class_name(kind))?;
        let error = class.call1((format!("{kind_name} ({name}): {reason}"),))?;
        error.setattr("status", kind)?;
        error.setattr("kind", kind)?;
        error.setattr("kind_name", kind_name)?;
        error.setattr("name", name)?;
        error.setattr("reason", reason)?;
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
            reason: "sample invalid input",
        }),
        2 => Fault::Core(Error::NoValue {
            reason: "sample no value",
        }),
        3 => Fault::NullPointer { name: "pd" },
        4 => Fault::Panic,
        _ => Fault::Unknown,
    }
}

/// Raise the sample Rust error of a C status kind through the error map (a test hook).
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, kind: i32) -> PyResult<()> {
    Err(to_py_err(py, &sample_fault(kind)))
}

/// Make the exception classes and add them to the module.
fn add_classes(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let builtins = py.import("builtins")?;
    let make_type = builtins.getattr("type")?;
    for (name, bases, status, doc) in CLASSES {
        let mut base_classes = Vec::with_capacity(bases.len());
        for base in bases {
            let class = match module.getattr(*base) {
                Ok(class) => class,
                Err(_) => builtins.getattr(*base)?,
            };
            base_classes.push(class.cast_into::<PyType>()?);
        }
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", MODULE)?;
        namespace.set_item("__doc__", doc)?;
        if let Some(status) = status {
            namespace.set_item("STATUS", status)?;
        }
        let bases = PyTuple::new(py, base_classes)?;
        let class = make_type.call1((name, bases, namespace))?;
        module.add(name, class)?;
    }
    Ok(())
}

/// The module `pyrmknots._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_classes(module)?;
    module.add("ABI3_MINIMUM", (3, 11))?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CLASSES, Error, Fault, class_name, kind_name, sample_fault, status_of};

    #[test]
    fn core_errors_map_to_the_c_status() {
        let invalid = Fault::Core(Error::InvalidInput {
            name: "pd",
            reason: "r",
        });
        assert_eq!(status_of(&invalid), (1, "pd", "r"));
        assert_eq!(
            status_of(&Fault::Core(Error::NoValue { reason: "r" })),
            (2, "", "r")
        );
        assert_eq!(status_of(&Fault::NullPointer { name: "out" }).0, 3);
        assert_eq!(status_of(&Fault::Panic).0, 4);
        assert_eq!(status_of(&Fault::Unknown).0, 5);
    }

    #[test]
    fn each_status_has_its_class() {
        let names = [
            "InvalidInputError",
            "NoValueError",
            "NullPointerError",
            "PanicError",
            "UnknownError",
        ];
        for (kind, name) in (1..=5).zip(names) {
            assert_eq!(class_name(status_of(&sample_fault(kind)).0), name);
        }
        assert_eq!(class_name(99), "UnknownError");
        assert_eq!(kind_name(1), "invalid_input");
        assert_eq!(kind_name(99), "unknown");
        assert_eq!(CLASSES.len(), 6);
    }
}
