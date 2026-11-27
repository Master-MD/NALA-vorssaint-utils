// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint

//! Minimal C-ABI boundary wrapping 100% Pure Safe Rust `nala-deck-core`.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;
use std::slice;

fn cstr_to_str<'a>(ptr: *const c_char) -> &'a str {
    if ptr.is_null() {
        return "";
    }
    // SAFETY: Caller passes a valid NUL-terminated UTF-8 C string from Swift.
    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

fn string_to_c_ptr(s: String) -> *mut c_char {
    match CString::new(s) {
        Ok(c) => c.into_raw(),
        Err(_) => CString::new("").map(CString::into_raw).unwrap_or(ptr::null_mut()),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_core_version() -> *mut c_char {
    string_to_c_ptr(nala_deck_core::NALA_DECK_VERSION.to_string())
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_fuzzy_score(query: *const c_char, candidate: *const c_char) -> i32 {
    let q = cstr_to_str(query);
    let c = cstr_to_str(candidate);
    nala_deck_core::fuzzy::fuzzy_score(q, c)
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_fnv1a64(data: *const u8, len: usize) -> u64 {
    if data.is_null() || len == 0 {
        return nala_deck_core::fnv1a64(&[]);
    }
    // SAFETY: Caller guarantees `data` points to `len` readable bytes.
    let bytes = unsafe { slice::from_raw_parts(data, len) };
    nala_deck_core::fnv1a64(bytes)
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_clean_url(url: *const c_char) -> *mut c_char {
    let u = cstr_to_str(url);
    string_to_c_ptr(nala_deck_core::url_clean::clean_url(u))
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_discover_apps_json() -> *mut c_char {
    let apps = nala_deck_core::agents::discover_nala_apps();
    string_to_c_ptr(nala_deck_core::agents::discovered_apps_json(&apps))
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_dream_proposals_json() -> *mut c_char {
    string_to_c_ptr(nala_deck_core::dream::proposals_json())
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_compile_ide_prompt(
    tool: *const c_char,
    proposal_id: *const c_char,
) -> *mut c_char {
    let t = cstr_to_str(tool);
    let pid = cstr_to_str(proposal_id);
    string_to_c_ptr(nala_deck_core::dream::compile_ide_prompt(t, pid))
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_gif_encode(
    pixels: *const u8,
    previous: *const u8,
    pixel_count: usize,
    width: u16,
    height: u16,
    palette: *const u8,
    palette_bytes: usize,
    out_len: *mut usize,
) -> *mut u8 {
    if out_len.is_null() || pixels.is_null() || palette.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Caller passes valid buffers matching pixel_count and palette_bytes.
    let px = unsafe { slice::from_raw_parts(pixels, pixel_count) };
    let prev = if previous.is_null() {
        None
    } else {
        Some(unsafe { slice::from_raw_parts(previous, pixel_count) })
    };
    let pal = unsafe { slice::from_raw_parts(palette, palette_bytes) };
    let Some(mut encoded) =
        nala_deck_core::gif_lzw::encode_gif_frame(px, prev, width, height, pal)
    else {
        unsafe { *out_len = 0 };
        return ptr::null_mut();
    };
    encoded.shrink_to_fit();
    let len = encoded.len();
    let raw = encoded.as_mut_ptr();
    std::mem::forget(encoded);
    unsafe { *out_len = len };
    raw
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: Pointer was allocated by CString::into_raw in this library.
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nala_deck_free_bytes(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        // SAFETY: Pointer and exact shrunk length came from Vec in nala_deck_gif_encode.
        unsafe {
            let _ = Vec::from_raw_parts(ptr, len, len);
        }
    }
}
