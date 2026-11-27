// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! 100% Pure Safe Rust GIF89a variable-width LZW frame encoder (0 unsafe, 0 C deps).
//! Drop-in memory-safe companion/replacement for unsafe C cgif_raw.

/// Encodes a single indexed frame (optionally delta-encoded against `previous`) into a valid
/// GIF89a byte stream with transparent unchanged pixels and variable-width LZW compression.
pub fn encode_gif_frame(
    pixels: &[u8],
    previous: Option<&[u8]>,
    width: u16,
    height: u16,
    palette: &[u8],
) -> Option<Vec<u8>> {
    let pixel_count = (width as usize).checked_mul(height as usize)?;
    if width == 0
        || height == 0
        || pixels.len() != pixel_count
        || pixel_count > 67_108_864
        || palette.len() < 6
        || palette.len() > 768
        || palette.len() % 3 != 0
    {
        return None;
    }
    if let Some(prev) = previous {
        if prev.len() != pixel_count {
            return None;
        }
    }

    let colors = palette.len() / 3;
    let mut entries: usize = 4;
    while entries <= colors && entries < 256 {
        entries *= 2;
    }
    let transparent = (entries - 1) as u8;

    let (mut left, mut top, mut right, mut bottom) = if previous.is_some() {
        (width as usize, height as usize, 0usize, 0usize)
    } else {
        (0usize, 0usize, width as usize - 1, height as usize - 1)
    };

    let w = width as usize;
    let h = height as usize;
    for y in 0..h {
        let row = &pixels[y * w..(y + 1) * w];
        let old_row = previous.map(|p| &p[y * w..(y + 1) * w]);
        for x in 0..w {
            let px = row[x];
            if (px as usize) >= colors || px == transparent {
                return None;
            }
            if let Some(old) = old_row {
                if px != old[x] {
                    if x < left {
                        left = x;
                    }
                    if x > right {
                        right = x;
                    }
                    if y < top {
                        top = y;
                    }
                    bottom = y;
                }
            }
        }
    }

    if left == w {
        left = 0;
        top = 0;
        right = 0;
        bottom = 0;
    }
    let rect_w = right - left + 1;
    let rect_h = bottom - top + 1;
    let mut rect = vec![0u8; rect_w * rect_h];
    for y in top..=bottom {
        let row = &pixels[y * w..(y + 1) * w];
        let old_row = previous.map(|p| &p[y * w..(y + 1) * w]);
        let dst = &mut rect[(y - top) * rect_w..(y - top + 1) * rect_w];
        for x in left..=right {
            let unchanged = old_row.map(|o| row[x] == o[x]).unwrap_or(false);
            dst[x - left] = if unchanged { transparent } else { row[x] };
        }
    }

    let mut gct_bits: u8 = 0;
    let mut e = entries;
    while e > 2 {
        e >>= 1;
        gct_bits += 1;
    }
    let min_code_size = (gct_bits + 1).max(2);

    let mut out = Vec::with_capacity(entries * 3 + rect.len() / 2 + 64);
    // GIF89a Header
    out.extend_from_slice(b"GIF89a");
    // Logical Screen Descriptor
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.push(0x80 | (gct_bits << 4) | gct_bits); // GCT present
    out.push(0); // bg color
    out.push(0); // pixel aspect
    // Global Color Table
    out.extend_from_slice(palette);
    let pad = entries * 3 - palette.len();
    out.resize(out.len() + pad, 0);

    // Graphic Control Extension (Disposal = Leave (1), Transparent Index active)
    out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x05, 0x00, 0x00, transparent, 0x00]);

    // Image Descriptor
    out.push(0x2C);
    out.extend_from_slice(&(left as u16).to_le_bytes());
    out.extend_from_slice(&(top as u16).to_le_bytes());
    out.extend_from_slice(&(rect_w as u16).to_le_bytes());
    out.extend_from_slice(&(rect_h as u16).to_le_bytes());
    out.push(0x00);

    // LZW Image Data
    out.push(min_code_size);
    let lzw_bytes = lzw_compress(&rect, min_code_size);
    for chunk in lzw_bytes.chunks(255) {
        out.push(chunk.len() as u8);
        out.extend_from_slice(chunk);
    }
    out.push(0x00); // Block Terminator
    out.push(0x3B); // GIF Trailer
    Some(out)
}

fn lzw_compress(indices: &[u8], min_code_size: u8) -> Vec<u8> {
    let clear_code: u16 = 1 << min_code_size;
    let eoi_code: u16 = clear_code + 1;
    let mut next_code: u16 = eoi_code + 1;
    let mut code_size: u8 = min_code_size + 1;

    // Flat open-addressed hash table (size 8192) for zero-alloc O(1) LZW dictionary lookup
    const TABLE_SIZE: usize = 8192;
    const EMPTY: u32 = u32::MAX;
    let mut keys = vec![EMPTY; TABLE_SIZE];
    let mut vals = vec![0u16; TABLE_SIZE];

    let mut out = Vec::with_capacity(indices.len() / 2 + 16);
    let mut bit_buf: u32 = 0;
    let mut bit_count: u8 = 0;

    let mut emit = |code: u16, bits: u8, out: &mut Vec<u8>| {
        bit_buf |= (code as u32) << bit_count;
        bit_count += bits;
        while bit_count >= 8 {
            out.push((bit_buf & 0xFF) as u8);
            bit_buf >>= 8;
            bit_count -= 8;
        }
    };

    emit(clear_code, code_size, &mut out);
    if indices.is_empty() {
        emit(eoi_code, code_size, &mut out);
        if bit_count > 0 {
            out.push((bit_buf & 0xFF) as u8);
        }
        return out;
    }

    let mut prefix: u16 = indices[0] as u16;
    for &k in &indices[1..] {
        let key: u32 = ((prefix as u32) << 8) | (k as u32);
        let mut slot = ((key.wrapping_mul(2654435761)) >> 19) as usize & (TABLE_SIZE - 1);
        let mut found: Option<u16> = None;
        while keys[slot] != EMPTY {
            if keys[slot] == key {
                found = Some(vals[slot]);
                break;
            }
            slot = (slot + 1) & (TABLE_SIZE - 1);
        }
        if let Some(code) = found {
            prefix = code;
        } else {
            emit(prefix, code_size, &mut out);
            if next_code < 4096 {
                keys[slot] = key;
                vals[slot] = next_code;
                if next_code == (1u16 << code_size) && code_size < 12 {
                    code_size += 1;
                }
                next_code += 1;
            } else {
                emit(clear_code, code_size, &mut out);
                keys.fill(EMPTY);
                next_code = eoi_code + 1;
                code_size = min_code_size + 1;
            }
            prefix = k as u16;
        }
    }
    emit(prefix, code_size, &mut out);
    emit(eoi_code, code_size, &mut out);
    if bit_count > 0 {
        out.push((bit_buf & 0xFF) as u8);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_gif89a_header_and_trailer() {
        let palette = [255, 0, 0, 0, 255, 0, 0, 0, 255];
        let pixels = [0u8, 1, 2, 0, 1, 2, 0, 1, 2];
        let gif = encode_gif_frame(&pixels, None, 3, 3, &palette).expect("gif");
        assert_eq!(&gif[..6], b"GIF89a");
        assert_eq!(*gif.last().unwrap(), 0x3B);
        // Delta frame with identical pixels produces compact transparent 1x1 update
        let delta = encode_gif_frame(&pixels, Some(&pixels), 3, 3, &palette).expect("delta");
        assert_eq!(&delta[..6], b"GIF89a");
        assert_eq!(*delta.last().unwrap(), 0x3B);
    }
}
