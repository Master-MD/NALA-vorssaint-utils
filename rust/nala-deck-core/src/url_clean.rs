// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Single-pass zero-regex URL tracking parameter sanitizer (sHeriFF Privacy Engine).

const TRACKING_EXACT: &[&str] = &[
    "fbclid",
    "gclid",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "twclid",
    "igshid",
    "igsh",
    "mc_cid",
    "mc_eid",
    "oly_anon_id",
    "oly_enc_id",
    "_hsenc",
    "_hsmi",
    "hsctatracking",
    "vero_id",
    "mkt_tok",
    "yclid",
    "si",
    "feature",
    "ref_src",
    "ref_url",
    "spm",
    "scid",
    "s_cid",
    "rb_clickid",
];

fn is_tracking_param(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    if lower.starts_with("utm_")
        || lower.starts_with("ga_")
        || lower.starts_with("pk_")
        || lower.starts_with("mtm_")
        || lower.starts_with("hsa_")
        || lower.starts_with("icid")
    {
        return true;
    }
    TRACKING_EXACT.contains(&lower.as_str())
}

/// Strips known tracking query parameters from an HTTP(S) URL in O(N) time without regexes.
pub fn clean_url(input: &str) -> String {
    let trimmed = input.trim();
    let lower_scheme = trimmed.to_ascii_lowercase();
    if !lower_scheme.starts_with("http://") && !lower_scheme.starts_with("https://") {
        return trimmed.to_string();
    }
    let (before_frag, frag) = match trimmed.split_once('#') {
        Some((a, b)) => (a, Some(b)),
        None => (trimmed, None),
    };
    let Some((base, query)) = before_frag.split_once('?') else {
        return trimmed.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            if pair.is_empty() {
                return false;
            }
            let key = pair.split_once('=').map(|(k, _)| k).unwrap_or(pair);
            !is_tracking_param(key)
        })
        .collect();

    let mut out = String::with_capacity(trimmed.len());
    out.push_str(base);
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(f) = frag {
        out.push('#');
        out.push_str(f);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_utm_and_preserves_meaningful_params() {
        let dirty = "https://example.org/watch?v=abc123&utm_source=x&fbclid=999&si=track#t=10";
        assert_eq!(clean_url(dirty), "https://example.org/watch?v=abc123#t=10");
        assert_eq!(
            clean_url("https://example.org/page?utm_medium=email"),
            "https://example.org/page"
        );
    }
}
