#!/usr/bin/env python3
# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
# Modification (2026-11-28): join local SIMBAD/Gaia research diagnostics.
"""Extend a local stellar report; SIMBAD associations do not prove identity."""
from __future__ import annotations
import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path

EXPECTED = {
    'base': '2d19d09a51c8284699983c910912b080a8821944475fc297d08aff60d6e43cc0',
    'bibliography': 'fe87e8fced4a49d4ee5fcb75d469dbff45afdf2e1039652fff2ec385db56f06a',
    'identifiers': '78fbd4328170f79b4885e6b8af8cdb4c473bf8583ae6687ddc316122a905ad77',
    'gaia_source': 'cfa52262c0f6dca625c5fe823b23a51d89b10d0f4902bdaa4d726cc352601350',
    'details': '3361dd87ef8392ec3c679653b4642b5a893d85adf1990cfe84afd07b6276ee62',
    'sensitivity': '0176173d192440ba916802002cee4c23a0fb6c3f691bfa3e46a56733349c4a30',
}


def read_pinned(path: Path, expected: str) -> bytes:
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f'Unexpected input digest: {path.name}')
    return data


def rows(data: bytes) -> list[dict[str, str]]:
    reader = csv.DictReader(io.StringIO(data.decode('utf-8-sig'), newline=''))
    if not reader.fieldnames or len(set(reader.fieldnames)) != len(reader.fieldnames):
        raise ValueError('Invalid CSV header')
    result = list(reader)
    if any(None in r or any(v is None for v in r.values()) for r in result):
        raise ValueError('Invalid CSV row')
    return result


def numeric_id(text: str, prefix: str) -> str:
    if not text.startswith(prefix):
        raise ValueError('Unexpected identity prefix')
    value = text[len(prefix):].strip()
    if not value.isascii() or not value.isdigit() or int(value) <= 0:
        raise ValueError('Invalid numeric identity')
    return value


def unique_by(items: list[dict], key: str) -> dict[str, dict]:
    result = {}
    for item in items:
        value = item[key]
        if value in result:
            raise ValueError('Duplicate identity')
        result[value] = item
    return result


def augment(base: dict, bib_rows: list[dict], id_rows: list[dict], gaia_rows: list[dict],
            detail_rows: list[dict], sensitivity_rows: list[dict]) -> dict:
    targets = base['name_only'] + base['strict_above_0_1_arcsec']
    bib = unique_by(bib_rows, 'id')
    by_hip = {numeric_id(k, 'HIP '): v for k, v in bib.items()}
    if len(targets) != 128 or len(by_hip) != 128 or set(by_hip) != {str(r['hip']) for r in targets}:
        raise ValueError('Unexpected SIMBAD target identities')
    association = {}
    for row in id_rows:
        if not row['gaia_id'].startswith('Gaia DR3 '):
            continue
        hip = numeric_id(row['hip_id'], 'HIP ')
        source_id = numeric_id(row['gaia_id'], 'Gaia DR3 ')
        if hip in association or source_id in association.values():
            raise ValueError('Ambiguous Gaia DR3 identifiers')
        association[hip] = source_id
    gaia = unique_by(gaia_rows, 'source_id')
    details = unique_by(detail_rows, 'hip')
    sensitivity = unique_by(sensitivity_rows, 'hip')
    if len(association) != 46 or set(gaia) != set(association.values()) or set(details) != set(association) or set(sensitivity) != set(association):
        raise ValueError('SIMBAD/Gaia input sets do not match')
    for record in targets:
        hip = str(record['hip'])
        item = by_hip[hip]
        record['simbad_references'] = {'coordinates': item['coo_bibcode'] or None,
                                       'proper_motion': item['pm_bibcode'] or None,
                                       'parallax': item['plx_bibcode'] or None}
        if hip not in association:
            record['simbad_gaia_diagnostic'] = None
            continue
        if record not in base['name_only'] or record['hip2'] is None or record['gaia_diagnostic'] is not None:
            raise ValueError('Alternate association is not from the 78 unmatched cases')
        src = gaia[association[hip]]
        a, b = float(details[hip]['separation_arcsec']), float(sensitivity[hip]['separation_arcsec'])
        if not all(math.isfinite(x) and x >= 0 for x in (a, b)) or details[hip]['assumed_zero_rv'] != 'true':
            raise ValueError('Invalid diagnostic')
        rv_flag = sensitivity[hip]['assumed_zero_rv']
        if rv_flag not in ('true', 'false'):
            raise ValueError('Invalid sensitivity policy')
        ruwe = float(src['ruwe']) if src['ruwe'] else None
        if ruwe is not None and (not math.isfinite(ruwe) or ruwe <= 0):
            raise ValueError('Invalid Gaia quality')
        record['simbad_gaia_diagnostic'] = {
            'association': 'SIMBAD DR3 identifier; not independently certified',
            'separation_arcsec_zero_rv': a, 'separation_arcsec_sensitivity': b,
            'sensitivity_used_gaia_radial_velocity': rv_flag == 'false',
            'gaia_ruwe': ruwe, 'gaia_proper_motion_available': bool(src['pmra'] and src['pmdec']),
            'gaia_crossmatch_flags': None,
        }
    base['simbad_input_sha256'] = EXPECTED
    return base


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    for name in EXPECTED:
        parser.add_argument('--' + name.replace('_', '-'), required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    data = {name: read_pinned(getattr(args, name), sha) for name, sha in EXPECTED.items()}
    report = augment(json.loads(data['base']), rows(data['bibliography']), rows(data['identifiers']),
                     rows(data['gaia_source']), rows(data['details']), rows(data['sensitivity']))
    with args.output.open('x', encoding='utf8', newline='\n') as stream:
        json.dump(report, stream, ensure_ascii=False, indent=2, allow_nan=False)
        stream.write('\n')
    print('Local report augmented with 46 SIMBAD/Gaia associations; identity remains unverified')


if __name__ == '__main__':
    main()
