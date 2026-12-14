//! The only module that dereferences foreign pointers. See include/acwrd2tx.h.
//! In particular, input, options and output must not overlap. The caller owns
//! the first two for the duration of a call. Rust owns every returned allocation.
use crate::{extract_with, Document, Error, Format, Limits};
use std::ffi::{c_char, c_int, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::{ptr, slice};

#[repr(C)]
pub struct Options {
    max_input_bytes: usize,
    max_output_bytes: usize,
    max_allocation_bytes: usize,
    max_work: usize,
    cancelled: Option<extern "C" fn(*mut c_void) -> c_int>,
    context: *mut c_void,
}

// Opaque to the caller. No Rust allocation ever goes through the C allocator.
pub struct Output {
    text: String,
    message: String,
    format: Option<&'static CStr>,
}

fn evaluate(result: crate::Result<Document>) -> (c_int, Output) {
    match result {
        Ok(doc) => {
            let name = match doc.format {
                Format::Word97 => c"Word 97-2003",
                Format::Word6 => c"Word 6/95",
                Format::Windows => c"Early Word for Windows",
                Format::Os2 => c"Word for OS/2",
                Format::Xenix => c"Word for SCO Xenix",
                Format::Dos => c"Word for DOS",
                Format::Mac => c"Classic Word for Macintosh",
            };
            let status = i32::from(!doc.warnings.is_empty());
            (
                status,
                Output {
                    text: doc.text,
                    message: doc.warnings.join("\n"),
                    format: Some(name),
                },
            )
        }
        Err(error) => (
            error.status(),
            Output {
                text: String::new(),
                message: error.to_string(),
                format: None,
            },
        ),
    }
}

#[no_mangle]
pub unsafe extern "C" fn acwrd2tx_extract(
    data: *const u8,
    size: usize,
    options: *const Options,
    out: *mut *mut Output,
) -> c_int {
    if out.is_null() {
        return Error::InvalidArgument.status();
    }
    // SAFETY: the C contract requires one aligned, writable pointer slot.
    unsafe {
        out.write(ptr::null_mut());
    }
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the optional pointer borrows an initialized C options record.
        let opts = unsafe { options.as_ref() };
        let mut limits = Limits::default();
        if let Some(o) = opts {
            for (dest, value) in [
                (&mut limits.input_bytes, o.max_input_bytes),
                (&mut limits.output_bytes, o.max_output_bytes),
                (&mut limits.allocation_bytes, o.max_allocation_bytes),
                (&mut limits.work, o.max_work),
            ] {
                if value != 0 {
                    *dest = value.min(*dest);
                }
            }
        }
        let cancel = || opts.is_some_and(|o| o.cancelled.is_some_and(|f| f(o.context) != 0));
        let result = if size > limits.input_bytes {
            Err(crate::INPUT_LIMIT)
        } else if size != 0 && data.is_null() {
            Err(Error::InvalidArgument)
        } else {
            // SAFETY: a nonempty buffer is readable and fixed for the call.
            // The input ceiling bounds length below isize::MAX on supported hosts.
            let bytes = if size == 0 {
                &[]
            } else {
                unsafe { slice::from_raw_parts(data, size) }
            };
            extract_with(bytes, limits, &cancel)
        };
        let (code, output) = evaluate(result);
        (code, Box::into_raw(Box::new(output)))
    }));
    match outcome {
        Ok((code, output)) => {
            // SAFETY: the same caller-owned slot receives the new owning handle.
            unsafe {
                out.write(output);
            }
            code
        }
        Err(_) => Error::Internal.status(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn acwrd2tx_free(output: *mut Output) {
    if !output.is_null() {
        // SAFETY: ownership of exactly one live handle returns to this library.
        unsafe {
            drop(Box::from_raw(output));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn acwrd2tx_text(output: *const Output) -> *const u8 {
    // SAFETY: the handle is null or live and borrowed until the call returns.
    unsafe { output.as_ref() }.map_or(ptr::null(), |v| v.text.as_ptr())
}

#[no_mangle]
pub unsafe extern "C" fn acwrd2tx_text_size(output: *const Output) -> usize {
    // SAFETY: the same lifetime requirement applies to every accessor.
    unsafe { output.as_ref() }.map_or(0, |v| v.text.len())
}

#[no_mangle]
pub unsafe extern "C" fn acwrd2tx_message(output: *const Output) -> *const u8 {
    // SAFETY: the caller holds the handle for the duration of the borrow.
    unsafe { output.as_ref() }.map_or(ptr::null(), |v| v.message.as_ptr())
}

#[no_mangle]
pub unsafe extern "C" fn acwrd2tx_message_size(output: *const Output) -> usize {
    // SAFETY: the caller holds the handle for the duration of the borrow.
    unsafe { output.as_ref() }.map_or(0, |v| v.message.len())
}

#[no_mangle]
pub unsafe extern "C" fn acwrd2tx_format(output: *const Output) -> *const c_char {
    // SAFETY: only a live or null handle is accepted. Format strings are static.
    unsafe { output.as_ref() }
        .and_then(|v| v.format)
        .map_or(ptr::null(), CStr::as_ptr)
}
