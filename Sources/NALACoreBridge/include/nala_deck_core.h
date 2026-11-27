// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#ifndef NALA_DECK_CORE_H
#define NALA_DECK_CORE_H

#include <stddef.h>
#include <stdint.h>

char *nala_deck_core_version(void);
int32_t nala_deck_fuzzy_score(const char *query, const char *candidate);
uint64_t nala_deck_fnv1a64(const uint8_t *data, size_t len);
char *nala_deck_clean_url(const char *url);
char *nala_deck_discover_apps_json(void);
char *nala_deck_dream_proposals_json(void);
char *nala_deck_compile_ide_prompt(const char *tool, const char *proposal_id);
uint8_t *nala_deck_gif_encode(
    const uint8_t *pixels,
    const uint8_t *previous,
    size_t pixel_count,
    uint16_t width,
    uint16_t height,
    const uint8_t *palette,
    size_t palette_bytes,
    size_t *out_len
);
void nala_deck_free_string(char *ptr);
void nala_deck_free_bytes(uint8_t *ptr, size_t len);

#endif
