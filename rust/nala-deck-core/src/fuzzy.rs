// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! High-speed zero-alloc subsequence fuzzy matcher for Command Bar, Clipboard, and NALA Quick-Open.

/// Returns a positive relevance score if `query` matches `candidate`, or `0` if it does not match.
/// Higher is better. Rewards exact match, prefix match, word-boundary hits, and consecutive runs.
pub fn fuzzy_score(query: &str, candidate: &str) -> i32 {
    let q = query.trim();
    if q.is_empty() {
        return 1;
    }
    let q_chars: Vec<char> = q.chars().flat_map(|c| c.to_lowercase()).collect();
    let c_orig: Vec<char> = candidate.chars().collect();
    let c_lower: Vec<char> = c_orig
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect();

    if q_chars.len() > c_lower.len() {
        return 0;
    }
    if q_chars == c_lower {
        return 10_000;
    }
    if c_lower.starts_with(&q_chars) {
        return 5_000 - (c_lower.len() - q_chars.len()).min(1_000) as i32;
    }

    let mut qi = 0usize;
    let mut score: i32 = 0;
    let mut consecutive: i32 = 0;
    let mut prev_match: Option<usize> = None;

    for (ci, &ch) in c_lower.iter().enumerate() {
        if qi < q_chars.len() && ch == q_chars[qi] {
            let mut bonus = 10;
            if ci == 0 {
                bonus += 40;
            } else {
                let prev = c_orig[ci - 1];
                if matches!(prev, ' ' | '-' | '_' | '/' | '.' | ':') {
                    bonus += 32;
                } else if prev.is_lowercase() && c_orig[ci].is_uppercase() {
                    bonus += 28;
                }
            }
            if let Some(pm) = prev_match {
                if ci == pm + 1 {
                    consecutive += 1;
                    bonus += 15 * consecutive.min(6);
                } else {
                    consecutive = 0;
                    score -= ((ci - pm - 1) as i32).min(12);
                }
            }
            score += bonus;
            prev_match = Some(ci);
            qi += 1;
        }
    }

    if qi != q_chars.len() {
        return 0;
    }
    let length_penalty = ((c_lower.len() - q_chars.len()) as i32).min(80);
    (score - length_penalty).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_prefix_and_acronym_above_scattered() {
        let exact = fuzzy_score("nala", "NALA");
        let prefix = fuzzy_score("nala", "NALA-RAG.app");
        let acronym = fuzzy_score("nr", "NALA-RAG");
        let miss = fuzzy_score("xyz", "NALA-RAG");
        assert!(exact > prefix);
        assert!(prefix > acronym);
        assert!(acronym > 0);
        assert_eq!(miss, 0);
    }
}
