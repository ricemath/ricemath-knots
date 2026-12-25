//! The pyo3 extension module `pyrmathknots._native_pyo3`.
//!
//! The module defines the exception classes of `pyrmathknots._errors` (the ctypes layer) with the
//! same names, bases, fields and status numbers, and maps each Rust error to the class that the
//! ctypes layer raises for the same C status.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_knots::Error;

mod alexander;
mod bracket;
mod braids;
mod colorings;
mod convert;
mod dehornoy;
mod diagram;
mod homfly;
mod keep;
mod moves;

/// The dotted name of the module.
const MODULE: &str = "pyrmathknots._native_pyo3";

/// A failure of a call through the module, as the C library reports it: the status (kind plus
/// 256 times the argument position plus one), the field name and the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    /// The C status.
    pub(crate) code: i32,
    /// The name of the field or argument.
    pub(crate) field: &'static str,
    /// What is wrong.
    pub(crate) reason: &'static str,
}

impl Fault {
    /// The fault of a core call: an invalid input names its argument position in `inputs`.
    pub(crate) fn of(error: &Error, inputs: &[&str]) -> Self {
        match error {
            Error::InvalidInput { name, reason } => {
                let position = inputs.iter().position(|input| input == name);
                Self {
                    code: 1 + position.map_or(0, |k| 256 * (i32::try_from(k).unwrap_or(0) + 1)),
                    field: name,
                    reason,
                }
            }
            Error::NoValue { reason } => Self {
                code: 2,
                field: "",
                reason,
            },
            _ => Self {
                code: 5,
                field: "",
                reason: "",
            },
        }
    }

    /// The fault of an input build: an invalid input is attributed to argument `position`.
    pub(crate) fn at(error: &Error, position: i32) -> Self {
        let mut fault = Self::of(error, &[]);
        if fault.code == 1 {
            fault.code += 256 * (position + 1);
        }
        fault
    }

    /// The fault of a core call that panicked.
    pub(crate) const PANIC: Self = Self {
        code: 4,
        field: "",
        reason: "the library had an internal error",
    };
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

/// The exception classes of `python/pyrmathknots/_errors.py`, base class first.
#[rustfmt::skip]
const CLASSES: [ClassSpec; 6] = [
    ("KnotsError", &["Exception"], 0, "ok", "A C status and its caller-owned detail record."),
    ("InvalidInputError", &["KnotsError", "ValueError"], 1, "invalid_input", "An input violates the core contract."),
    ("NoValueError", &["KnotsError", "ArithmeticError"], 2, "no_value", "The result exceeds the core capacity."),
    ("NullPointerError", &["KnotsError"], 3, "null_pointer", "A required C pointer is null."),
    ("PanicError", &["KnotsError"], 4, "panic", "The core call panicked."),
    ("UnknownError", &["KnotsError"], 5, "unknown_error", "An unknown or future C error occurred."),
];

/// The class spec that the ctypes layer raises for a nonzero C status kind.
fn spec_of(kind: i32) -> ClassSpec {
    let found = CLASSES.iter().skip(1).find(|spec| spec.2 == kind);
    found.copied().unwrap_or(CLASSES[5])
}

/// Map a fault to an instance of the class that the ctypes layer raises for the same C status,
/// with the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
pub(crate) fn to_py_err(py: Python<'_>, fault: &Fault) -> PyErr {
    let build = || -> PyResult<PyErr> {
        let kind = fault.code & 255;
        let (class_name, _, _, kind_name, _) = spec_of(kind);
        let (name, reason) = (fault.field, fault.reason);
        let class = py.import(MODULE)?.getattr(class_name)?;
        let error = class.call1((format!("{kind_name} ({name}): {reason}"),))?;
        for (field, value) in [("kind_name", kind_name), ("name", name), ("reason", reason)] {
            error.setattr(field, value)?;
        }
        error.setattr("status", fault.code)?;
        error.setattr("kind", kind)?;
        if fault.code >= 256 {
            error.setattr("position", (fault.code >> 8) - 1)?;
        } else {
            error.setattr("position", py.None())?;
        }
        Ok(PyErr::from_value(error))
    };
    build().unwrap_or_else(|error| error)
}

/// A sample fault for a C status; the tests raise it through [`to_py_err`].
fn sample_fault(code: i32) -> Fault {
    match code & 255 {
        1 => Fault::of(
            &Error::InvalidInput {
                name: "pd",
                reason: "sample",
            },
            &[],
        ),
        2 => Fault::of(&Error::NoValue { reason: "sample" }, &[]),
        3 => Fault {
            code,
            field: "pd",
            reason: "the pointer is null",
        },
        4 => Fault::PANIC,
        _ => Fault {
            code,
            field: "",
            reason: "",
        },
    }
}

/// Raise the sample fault of a C status kind through the error map (a test hook).
#[pyfunction]
fn raise_status(py: Python<'_>, kind: i32) -> PyResult<()> {
    Err(to_py_err(py, &sample_fault(kind)))
}

/// The module `pyrmathknots._native_pyo3`: the exception classes, `ABI3_MINIMUM` and the test hook.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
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
    module.add("__version__", ricemath_knots::VERSION)?;
    alexander::register(module)?;
    bracket::register(module)?;
    braids::register(module)?;
    colorings::register(module)?;
    dehornoy::register(module)?;
    diagram::register(module)?;
    homfly::register(module)?;
    moves::register(module)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)
}

#[cfg(test)]
mod tests {
    use super::{Fault, sample_fault, spec_of};
    use ricemath_knots::Error;

    #[test]
    fn each_fault_maps_to_the_class_of_its_c_status() {
        let names = [
            "InvalidInputError",
            "NoValueError",
            "NullPointerError",
            "PanicError",
        ];
        for (kind, name) in (1..=4).zip(names) {
            assert_eq!(spec_of(sample_fault(kind).code & 255).0, name);
        }
        assert_eq!(spec_of(sample_fault(9).code).0, "UnknownError");
        assert_eq!(spec_of(99).0, "UnknownError");
    }

    #[test]
    fn invalid_input_names_its_argument_position() {
        let error = Error::InvalidInput {
            name: "j",
            reason: "r",
        };
        assert_eq!(Fault::of(&error, &["pd", "i", "j"]).code, 1 + 256 * 3);
        assert_eq!(Fault::of(&error, &["pd"]).code, 1);
        assert_eq!(Fault::at(&error, 1).code, 1 + 256 * 2);
        assert_eq!(Fault::at(&Error::NoValue { reason: "r" }, 1).code, 2);
    }
}
