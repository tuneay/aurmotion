//! The WebAssembly exports (wasm32 only, ADR 0074): three functions over linear memory. The host
//! allocates two buffers, writes a function name and the JSON text of its input, calls, reads
//! the result buffer and frees all three. Nothing else crosses: no imports, no globals, no
//! callbacks, so the module needs nothing from its host but memory.
#![expect(
    unsafe_code,
    reason = "the FFI boundary with the host: raw pointers into linear memory (CLAUDE.md §5)"
)]

use std::ptr;

/// Allocates `len` zeroed bytes for the host to write into; free with [`atelier_free`].
#[unsafe(no_mangle)]
pub extern "C" fn atelier_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast::<u8>()
}

/// Frees a buffer that [`atelier_alloc`] or [`atelier_call`] returned.
///
/// # Safety
///
/// `ptr` and `len` are exactly a pointer and length this module returned, and each buffer is
/// freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn atelier_free(ptr: *mut u8, len: usize) {
    // SAFETY: the pointer and length come from a boxed slice of that length this module leaked,
    // and the host frees it once; rebuilding the box drops it with the layout it was made with.
    drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// Runs [`crate::call`] on a function name (UTF-8) and an input (JSON text) in host-written
/// buffers. Returns the result buffer as `(pointer << 32) | length`; the host frees it with
/// [`atelier_free`].
///
/// # Safety
///
/// Both ranges are buffers from [`atelier_alloc`] (non-null even when empty), at least as long
/// as the lengths given, and alive for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn atelier_call(
    name: *const u8,
    name_len: usize,
    input: *const u8,
    input_len: usize,
) -> u64 {
    // SAFETY: the host passes two live buffers from `atelier_alloc` with their lengths; neither
    // is written while this call reads it.
    let (name, input) = unsafe {
        (
            std::slice::from_raw_parts(name, name_len),
            std::slice::from_raw_parts(input, input_len),
        )
    };
    let out = crate::call(std::str::from_utf8(name).unwrap_or(""), input).into_boxed_slice();
    let len = u64::try_from(out.len()).unwrap_or(0);
    let addr = u64::try_from(Box::into_raw(out).cast::<u8>().addr()).unwrap_or(0);
    (addr << 32) | len
}
