#!/usr/bin/env python3
# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars: https://www.virgostars.it/
# Modification (2026-11-28): count Gaia crossmatch flags in local diagnostics.
"""Count Gaia crossmatch flags, without publishing data or certifying accuracy."""
from __future__ import annotations

import csv
import hashlib
import io
import json
import math
from pathlib import Path
import re
import sys


def pinned_csv(path: Path, digest: str) -> list[dict[str, str]]:
    if not re.fullmatch(r'[0-9a-f]{64}', digest):
        raise ValueError('expected a lower-case SHA-256 digest')
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest:
        raise ValueError('input SHA-256 mismatch')
    reader = csv.DictReader(io.StringIO(raw.decode('utf-8-sig'), newline=''))
    if not reader.fieldnames or len(set(reader.fieldnames)) != len(reader.fieldnames):
        raise ValueError('missing or duplicate CSV headers')
    rows = list(reader)
    if any(None in row or any(value is None for value in row.values()) for row in rows):
        raise ValueError('malformed CSV row')
    return rows


def summarize(gaia: list[dict[str, str]], diagnostic: list[dict[str, str]], threshold: float) -> dict:
    if not math.isfinite(threshold) or threshold <= 0:
        raise ValueError('threshold must be positive and finite')
    matches = {}
    for row in gaia:
        hip = row['original_ext_source_id']
        flag = row['xm_flag']
        if not re.fullmatch(r'[1-9][0-9]*', hip) or not re.fullmatch(r'0|[1-9][0-9]*', flag) or hip in matches:
            raise ValueError('invalid or duplicate Gaia HIP or flag')
        matches[hip] = int(flag)
    groups = {'above': [], 'at_or_below': []}
    seen = set()
    for row in diagnostic:
        hip = row['hip']
        if hip in seen or hip not in matches:
            raise ValueError('duplicate or unmatched diagnostic HIP')
        try:
            separation = float(row['separation_arcsec'])
        except ValueError as exc:
            raise ValueError('invalid diagnostic separation') from exc
        if not math.isfinite(separation) or separation < 0:
            raise ValueError('invalid diagnostic separation')
        seen.add(hip)
        groups['above' if separation > threshold else 'at_or_below'].append(matches[hip])
    if not seen or seen != matches.keys():
        raise ValueError('Gaia and diagnostic identity sets must be equal and nonempty')
    def counts(flags):
        return {'total': len(flags), 'two_parameter': sum(bool(f & 16) for f in flags),
                'special_position_error_treatment': sum(bool(f & 32) for f in flags),
                'special_gaia_quality_treatment': sum(bool(f & 64) for f in flags),
                'any_16_32_64': sum(bool(f & (16 | 32 | 64)) for f in flags)}
    return {'threshold_arcsec': threshold, 'above': counts(groups['above']),
            'at_or_below': counts(groups['at_or_below']),
            'note': 'Descriptive crossmatch flags, not identity or accuracy certification'}


def main() -> None:
    if len(sys.argv) != 6:
        raise SystemExit('Usage: python scripts/summarize_gaia_flags.py <gaia.csv> <sha256> <diagnostic.csv> <sha256> <threshold-arcsec>')
    gaia = pinned_csv(Path(sys.argv[1]), sys.argv[2])
    diagnostic = pinned_csv(Path(sys.argv[3]), sys.argv[4])
    print(json.dumps(summarize(gaia, diagnostic, float(sys.argv[5])), sort_keys=True))


if __name__ == '__main__':
    main()
