//! What every function needs to read its arguments and to report failures.

use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::error::{CPX_OK, Failure, cpx_error, cpx_status};

/// Runs the body of a function. A panic would be a bug. It ends here, because
/// it must not reach the caller.
///
/// # Safety
///
/// `error` must be null or valid for writing.
pub unsafe fn guard(
    error: *mut *mut cpx_error,
    body: impl FnOnce() -> Result<(), Failure>,
) -> cpx_status {
    let result = catch_unwind(AssertUnwindSafe(body)).unwrap_or(Err(Failure::Internal));
    let (status, handle) = match result {
        Ok(()) => (CPX_OK, std::ptr::null_mut()),
        Err(failure) if error.is_null() => (failure.status(), std::ptr::null_mut()),
        Err(failure) => (failure.status(), Box::into_raw(Box::new(failure.into()))),
    };
    if !error.is_null() {
        // SAFETY: the caller guarantees that it can be written.
        unsafe { error.write(handle) };
    }
    status
}

/// Runs the body of a function that cannot fail. The result is the default if
/// there is a bug.
pub fn guard_value<T>(default: T, body: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(body)).unwrap_or(default)
}

/// Reads bytes. The pointer may be null if there are none.
///
/// # Safety
///
/// `data` must point to `length` bytes that do not change during `'a`.
pub unsafe fn bytes<'a>(data: *const c_char, length: usize) -> Result<&'a [u8], Failure> {
    if length == 0 {
        return Ok(&[]);
    }
    if data.is_null() {
        return Err(Failure::Null);
    }
    if isize::try_from(length).is_err() {
        return Err(Failure::argument("a length is larger than the memory"));
    }
    // SAFETY: it is not null, the length was checked, and the caller guarantees
    // the rest.
    Ok(unsafe { std::slice::from_raw_parts(data.cast(), length) })
}

/// Reads text, which must be UTF-8.
///
/// # Safety
///
/// As for [`bytes`].
pub unsafe fn text<'a>(data: *const c_char, length: usize) -> Result<&'a str, Failure> {
    // SAFETY: the caller guarantees the same.
    let bytes = unsafe { bytes(data, length) }?;
    str::from_utf8(bytes).map_err(|e| Failure::Encoding(e.valid_up_to()))
}

/// Reads text for which null means that there is none.
///
/// # Safety
///
/// As for [`bytes`].
pub unsafe fn optional<'a>(data: *const c_char, length: usize) -> Result<Option<&'a str>, Failure> {
    if data.is_null() && length == 0 {
        return Ok(None);
    }
    // SAFETY: the caller guarantees the same.
    unsafe { text(data, length) }.map(Some)
}

/// Reads an array. The pointer may be null if it is empty.
///
/// # Safety
///
/// `data` must point to `count` values that do not change during `'a`.
pub unsafe fn array<'a, T>(data: *const T, count: usize) -> Result<&'a [T], Failure> {
    if count == 0 {
        return Ok(&[]);
    }
    if data.is_null() {
        return Err(Failure::Null);
    }
    let size = count.checked_mul(size_of::<T>());
    if size.is_none_or(|size| isize::try_from(size).is_err()) {
        return Err(Failure::argument("a count is larger than the memory"));
    }
    // SAFETY: it is not null, the size was checked, and the caller guarantees
    // the rest.
    Ok(unsafe { std::slice::from_raw_parts(data, count) })
}

/// Reads a handle.
///
/// # Safety
///
/// It must be null or a handle that is not freed or changed during `'a`.
pub unsafe fn handle<'a, T>(handle: *const T) -> Result<&'a T, Failure> {
    // SAFETY: the caller guarantees it.
    unsafe { handle.as_ref() }.ok_or(Failure::Null)
}

/// Reads a handle to change it.
///
/// # Safety
///
/// It must be null or a handle that nobody else uses during `'a`.
pub unsafe fn handle_mut<'a, T>(handle: *mut T) -> Result<&'a mut T, Failure> {
    // SAFETY: the caller guarantees it.
    unsafe { handle.as_mut() }.ok_or(Failure::Null)
}

/// The place for a new handle.
pub struct Out<T>(*mut *mut T);

impl<T> Out<T> {
    /// Sets it to null, so that it has a value even if the function fails.
    ///
    /// # Safety
    ///
    /// `place` must be null or valid for writing until the last use.
    pub unsafe fn new(place: *mut *mut T) -> Result<Self, Failure> {
        if place.is_null() {
            return Err(Failure::Null);
        }
        // SAFETY: it is not null, and the caller guarantees the rest.
        unsafe { place.write(std::ptr::null_mut()) };
        Ok(Out(place))
    }

    pub fn set(self, value: T) {
        // SAFETY: `new` got the guarantee that it can be written.
        unsafe { self.0.write(Box::into_raw(Box::new(value))) };
    }
}

/// Frees a handle.
///
/// # Safety
///
/// It must be null or come from [`Out::set`] or `Box::into_raw`, and nobody may
/// use it any more.
pub unsafe fn free<T>(handle: *mut T) {
    if !handle.is_null() {
        guard_value((), || {
            // SAFETY: the caller guarantees it.
            drop(unsafe { Box::from_raw(handle) });
        });
    }
}

/// Returns a text that belongs to a handle, or null.
///
/// # Safety
///
/// `length` must be null or valid for writing.
pub unsafe fn give(text: Option<&str>, length: *mut usize) -> *const c_char {
    if !length.is_null() {
        // SAFETY: it is not null, and the caller guarantees the rest.
        unsafe { length.write(text.map_or(0, str::len)) };
    }
    text.map_or(std::ptr::null(), |text| text.as_ptr().cast())
}
