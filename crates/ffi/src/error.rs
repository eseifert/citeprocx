use std::ffi::c_char;

use citeprocx::{Error, ErrorKind};

use crate::boundary::{free, give};

/// The result of a function that can fail.
pub type cpx_status = i32;

/// Success.
pub const CPX_OK: cpx_status = 0;
/// The input is not well-formed XML or JSON.
pub const CPX_ERROR_SYNTAX: cpx_status = 1;
/// The input is well-formed, but not a valid style, locale or reference, or a
/// call names a reference or citation that does not exist.
pub const CPX_ERROR_INVALID: cpx_status = 2;
/// The input or the work that it causes exceeds one of the `cpx_limits`.
pub const CPX_ERROR_LIMIT: cpx_status = 3;
/// An argument is null, not UTF-8 or a number without a meaning. This is a
/// mistake in the calling program.
pub const CPX_ERROR_ARGUMENT: cpx_status = 4;
/// A bug in the library. A document in which it happens cannot be used any
/// more, only freed.
pub const CPX_ERROR_INTERNAL: cpx_status = 5;

/// Why a function failed.
#[derive(Debug)]
pub enum Failure {
    Core(Error),
    Null,
    /// Text is not UTF-8 from this byte on.
    Encoding(usize),
    Argument(String),
    Limit(String),
    Internal,
}

impl Failure {
    pub fn argument(message: impl Into<String>) -> Self {
        Failure::Argument(message.into())
    }

    pub fn limit(message: impl Into<String>) -> Self {
        Failure::Limit(message.into())
    }

    pub fn status(&self) -> cpx_status {
        match self {
            Failure::Core(error) => match error.kind() {
                ErrorKind::Syntax => CPX_ERROR_SYNTAX,
                ErrorKind::Limit => CPX_ERROR_LIMIT,
                _ => CPX_ERROR_INVALID,
            },
            Failure::Null | Failure::Encoding(_) | Failure::Argument(_) => CPX_ERROR_ARGUMENT,
            Failure::Limit(_) => CPX_ERROR_LIMIT,
            Failure::Internal => CPX_ERROR_INTERNAL,
        }
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Failure::Core(error)
    }
}

/// Explains why a function failed.
pub struct cpx_error {
    status: cpx_status,
    message: String,
    offset: Option<usize>,
}

impl From<Failure> for cpx_error {
    fn from(failure: Failure) -> Self {
        let status = failure.status();
        let (message, offset) = match failure {
            Failure::Core(error) => (error.message().to_owned(), error.offset()),
            Failure::Null => ("a required pointer is null".to_owned(), None),
            Failure::Encoding(offset) => ("the text is not UTF-8".to_owned(), Some(offset)),
            Failure::Argument(message) | Failure::Limit(message) => (message, None),
            Failure::Internal => ("a bug in citeprocx, please report it".to_owned(), None),
        };
        cpx_error {
            status,
            message,
            offset,
        }
    }
}

/// Returns the status with which the function failed.
///
/// # Safety
///
/// `error` must be null or an error that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_error_status(error: *const cpx_error) -> cpx_status {
    // SAFETY: the caller guarantees it.
    unsafe { error.as_ref() }.map_or(CPX_OK, |error| error.status)
}

/// Returns an explanation in English. It belongs to the error.
///
/// # Safety
///
/// `error` must be null or an error that was not freed, and `length` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_error_message(
    error: *const cpx_error,
    length: *mut usize,
) -> *const c_char {
    // SAFETY: the caller guarantees it.
    unsafe { give(error.as_ref().map(|error| error.message.as_str()), length) }
}

/// Finds the byte of the input at which the error is. Returns false if the
/// error has no such place, and then leaves `offset` as it is.
///
/// # Safety
///
/// `error` must be null or an error that was not freed, and `offset` null or
/// valid for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_error_offset(error: *const cpx_error, offset: *mut usize) -> bool {
    // SAFETY: the caller guarantees it.
    let found = unsafe { error.as_ref() }.and_then(|error| error.offset);
    if let Some(found) = found
        && !offset.is_null()
    {
        // SAFETY: it is not null, and the caller guarantees the rest.
        unsafe { offset.write(found) };
    }
    found.is_some()
}

/// Frees an error. Null is ignored.
///
/// # Safety
///
/// `error` must be null or an error that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpx_error_free(error: *mut cpx_error) {
    // SAFETY: the caller guarantees it.
    unsafe { free(error) };
}
