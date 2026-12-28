use std::fmt;
use std::ops::Range;

/// An error returned by [`eval`](crate::eval).
///
/// The [`Display`](fmt::Display) output is a short English message without any prefix,
/// e.g. `Not enough operands for operator '+'`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An operator did not have enough operands on the stack.
    NotEnoughOperands {
        /// The operator token, e.g. `"+"`.
        operator: String,
    },
    /// A token was neither a number nor a known operator.
    InvalidToken(String),
    /// A number token was not finite, e.g. `inf`, `nan` or `1e400`.
    NonFiniteNumber(String),
    /// An operator produced a value that is not finite,
    /// e.g. division by zero, `0 0 /` (NaN) or an overflow.
    NonFiniteResult {
        /// The operator token, e.g. `"/"`.
        operator: String,
    },
    /// The operand of `!` was not a non-negative integer, e.g. `2.5` or `-1`.
    InvalidFactorialOperand(f64),
    /// No value was left on the stack, e.g. for an empty expression.
    NoResult,
    /// More than one value was left on the stack.
    TooManyValues,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotEnoughOperands { operator } => {
                write!(f, "Not enough operands for operator '{operator}'")
            }
            Error::InvalidToken(token) => write!(f, "Invalid token: {token}"),
            Error::NonFiniteNumber(token) => write!(f, "Not a finite number: {token}"),
            Error::NonFiniteResult { operator } => {
                write!(f, "Result of operator '{operator}' is not a finite number")
            }
            Error::InvalidFactorialOperand(value) => {
                write!(f, "Factorial requires a non-negative integer, got {value}")
            }
            Error::NoResult => write!(f, "No result."),
            Error::TooManyValues => write!(f, "Too many values in the stack."),
        }
    }
}

impl std::error::Error for Error {}

/// An error returned by [`eval_located`](crate::eval_located): an [`Error`] and its position.
///
/// The [`Display`](fmt::Display) output is that of the [`Error`], without the position.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct LocatedError {
    /// What went wrong.
    pub error: Error,
    /// The byte range, in the expression, of the token that failed.
    ///
    /// `None` if the error belongs to the expression as a whole:
    /// [`Error::NoResult`] and [`Error::TooManyValues`].
    pub span: Option<Range<usize>>,
}

impl fmt::Display for LocatedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}

impl std::error::Error for LocatedError {}

impl From<LocatedError> for Error {
    fn from(located: LocatedError) -> Self {
        located.error
    }
}
