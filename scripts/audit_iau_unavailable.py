#!/usr/bin/env python3
# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
# Modification (2026-11-28): prepare a local stellar follow-up report.
"""Summarize local, hash-pinned HIP/Gaia diagnostics; do not publish inputs.

The result contains derived Gaia information and is for local review. A
crossmatch or a threshold comparison is not an identity or accuracy approval.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path

EXPECTED = {
    'catalog': '223cebd1c9b19c0338ece91ec2d338a49503d54f30b30f79f0b8c606aad20599',
    'hip1': '58ceabb104d647160d9437ce6e513a02a036bb4ad9f8879a5a22fd52943616e0',
    'hip2': 'c45d6325bd59dd691764af173a9702e543804a2b6c1d9fea59210e8332e50a4a',
    'missing_gaia': '9a91d8ea81bd8d95bdc03f3c8d55bd8091f186966ee33b99e100f2020aa866f1',
    'missing_details': 'a7d78229c301cb47bc57c3d0b9b069db0ea80ff52763098735fb6d3a63348419',
    'missing_rv': '83cfff11a389dcbc9df3974ba28b6173b46de683c71d1dbbdf96dcbe25581906',
    'strict_gaia': '1578898c6e888bd63553401b6cd2b90cea944a19c504bddc1136e0bd4e5f0408',
    'strict_details': '743353399c5affda768d31e66531cc812456a04c6088f0c380c70bf1143a1b97',
    'strict_rv': 'f915edaccc1421f1ad1187115af8ec168ad9705f003822a2f481cc7eb1bb01c6',
}


def read_pinned(path: Path, digest: str) -> bytes:
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f'Unexpected input digest: {path.name}')
    return data


def separation_arcsec(a_ra: float, a_dec: float, b_ra: float, b_dec: float) -> float:
    a, d, b, e = map(math.radians, (a_ra, a_dec, b_ra, b_dec))
    h = math.sin((e - d) / 2) ** 2 + math.cos(d) * math.cos(e) * math.sin((b - a) / 2) ** 2
    return math.degrees(2 * math.asin(math.sqrt(min(1.0, max(0.0, h))))) * 3600


def read_rows(data: bytes, key: str) -> dict[str, dict[str, str]]:
    reader = csv.DictReader(io.StringIO(data.decode('utf-8-sig'), newline=''))
    if not reader.fieldnames or key not in reader.fieldnames or len(set(reader.fieldnames)) != len(reader.fieldnames):
        raise ValueError('Unexpected CSV header')
    result = {}
    for row in reader:
        identity = row.get(key, '')
        if (not identity.isascii() or not identity.isdigit() or int(identity) <= 0 or identity in result
                or None in row or any(value is None for value in row.values())):
            raise ValueError('Invalid or duplicate CSV identity')
        result[identity] = row
    return result


def diagnostics(original: dict, sensitivity: dict, source: dict) -> dict:
    if set(original) != set(sensitivity) or set(original) != set(source):
        raise ValueError('Gaia and diagnostic identity sets differ')
    result = {}
    for hip, row in original.items():
        second, gaia = sensitivity[hip], source[hip]
        a, b = float(row['separation_arcsec']), float(second['separation_arcsec'])
        if not all(math.isfinite(x) and x >= 0 for x in (a, b)):
            raise ValueError('Invalid angular separation')
        if row['assumed_zero_rv'] != 'true' or second['assumed_zero_rv'] not in ('true', 'false'):
            raise ValueError('Unexpected radial velocity policy')
        result[hip] = {'separation_arcsec_zero_rv': a, 'separation_arcsec_sensitivity': b,
                       'sensitivity_used_gaia_radial_velocity': second['assumed_zero_rv'] == 'false',
                       'gaia_xm_flag': int(gaia['xm_flag']),
                       'gaia_ruwe': float(gaia['ruwe']) if gaia['ruwe'] else None}
    return result


def build_report(catalog: list, hip1_data: bytes, hip2_data: bytes, missing: dict, strict: dict) -> dict:
    wanted = {int(r['identifier'].removeprefix('HIP ')): r['name'] for r in catalog if r['astrometry'] is None}
    if len(wanted) != 122:
        raise ValueError('Unexpected bundled name-only count')
    h1, h2 = {}, {}
    lines1 = hip1_data.decode('ascii').splitlines()
    lines2 = hip2_data.decode('ascii').splitlines()
    if len(lines1) != 118218 or len(lines2) != 117955:
        raise ValueError('Unexpected Hipparcos source record count')
    for line in lines1:
        if len(line) != 450:
            raise ValueError('Unexpected Hipparcos I/239 record length')
        hip = int(line[8:14])
        if hip not in wanted:
            continue
        row = line.split('|')
        if hip in h1:
            raise ValueError('Duplicate Hipparcos I/239 identity')
        h1[hip] = tuple(float(row[i]) for i in (8, 9, 12, 13)) if all(row[i].strip() for i in (8, 9, 12, 13)) else None
    for line in lines2:
        if len(line) != 276:
            raise ValueError('Unexpected Hipparcos I/311 record length')
        hip = int(line[:6])
        if hip not in wanted:
            continue
        if hip in h2:
            raise ValueError('Duplicate Hipparcos I/311 identity')
        parallax, error = float(line[43:50]), float(line[83:89])
        h2[hip] = {'solution': int(line[7:10]), 'components': int(line[13:14]),
                   'parallax_snr': parallax / error if error > 0 else None,
                   'position_and_pm': (math.degrees(float(line[15:28])), math.degrees(float(line[29:42])),
                                       float(line[51:59]), float(line[60:68]))}
    if len(h1) != 122 or len(h2) != 121 or len(missing) != 43:
        raise ValueError('Unexpected local follow-up coverage')
    rows = []
    for hip, name in sorted(wanted.items()):
        old, new = h1.get(hip), h2.get(hip)
        same_epoch = None
        if old is not None and new is not None:
            pos = new['position_and_pm']
            same_epoch = {'direction_arcsec': separation_arcsec(old[0], old[1], pos[0], pos[1]),
                          'proper_motion_difference_mas_per_year': math.hypot(old[2] - pos[2], old[3] - pos[3])}
        rows.append({'name': name, 'hip': hip, 'hip1_astrometry_present': old is not None,
                     'hip2': None if new is None else {k: v for k, v in new.items() if k != 'position_and_pm'},
                     'hip1_hip2_same_epoch': same_epoch, 'gaia_diagnostic': missing.get(str(hip)),
                     'status': 'requires_individual_scientific_review'})
    affected = {int(r['identifier'].removeprefix('HIP ')): r['name'] for r in catalog if r['astrometry'] is not None}
    flagged = [{'name': affected[int(hip)], 'hip': int(hip), **diag} for hip, diag in strict.items()
               if diag['separation_arcsec_zero_rv'] > 0.1]
    if len(flagged) != 6:
        raise ValueError('Unexpected strict-diagnostic outlier count')
    return {'kind': 'LOCAL_DIAGNOSTIC_NOT_CERTIFICATION', 'inputs_sha256': EXPECTED,
            'contract': 'ICRS barycentric directions; J1991.25 Hipparcos, J2016.0 TCB approximated as TDB; arcseconds and mas/Julian year',
            'name_only': rows, 'strict_above_0_1_arcsec': flagged}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    for key in EXPECTED:
        parser.add_argument('--' + key.replace('_', '-'), required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    data = {key: read_pinned(getattr(args, key), value) for key, value in EXPECTED.items()}
    missing = diagnostics(read_rows(data['missing_details'], 'hip'), read_rows(data['missing_rv'], 'hip'),
                          read_rows(data['missing_gaia'], 'original_ext_source_id'))
    strict = diagnostics(read_rows(data['strict_details'], 'hip'), read_rows(data['strict_rv'], 'hip'),
                         read_rows(data['strict_gaia'], 'original_ext_source_id'))
    report = build_report(json.loads(data['catalog']), data['hip1'], data['hip2'], missing, strict)
    with args.output.open('x', encoding='utf-8', newline='\n') as file:
        json.dump(report, file, indent=2, ensure_ascii=False, allow_nan=False)
        file.write('\n')
    print(f"Local report: {len(report['name_only'])} name-only stars, {len(report['strict_above_0_1_arcsec'])} strict outliers")


if __name__ == '__main__':
    main()
