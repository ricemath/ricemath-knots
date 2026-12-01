//! The error type of every function, and the shared error builders.
//!
//! Design point C3 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments, and computes nothing before they pass. The first input that fails is the name in
//! the error.

use core::fmt;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a PD code that breaks a rule of [`PdCode::new`](crate::PdCode::new),
    /// a braid word that breaks a rule of [`BraidWord::new`](crate::BraidWord::new), or an
    /// argument outside the stated range of a function (for example a link where the function
    /// takes a knot, or a diagram above the crossing limit of a function).
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result does not fit its type (an integer overflow, a
    /// polynomial with more terms than its type holds, a braid word above its length limit).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`].
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// The error [`Error::NoValue`] of an integer result that does not fit its type.
pub(crate) fn overflow() -> Error {
    no_value("the result or an intermediate value does not fit the integer type")
}

#[cfg(test)]
mod tests {
    use super::{Error, invalid, no_value, overflow};

    #[test]
    fn builders() {
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
        assert!(matches!(overflow(), Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "pd",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input pd: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
