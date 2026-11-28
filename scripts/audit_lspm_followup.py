#!/usr/bin/env python3
# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
# Modification (2026-11-29): investigate the origin of LSPM proper motions.
"""Compare locally obtained LSPM references; output is not a validation.

Inputs are separately obtained and are not redistributed by this repository.
The LSPM identifier may denote multiple components, and catalogues can share
observations. Angular motions alone cannot validate a stellar position model.
"""
from __future__ import annotations

import argparse
import base64
import csv
import hashlib
import io
import json
import math
from pathlib import Path
import struct
import xml.etree.ElementTree as ET

EXPECTED = {
    'followup': '5b42bfa83f6d5551672d13058a9f78da5a766f54804124120724d5755230bf24',
    'simbad': '14748f2c1792a45765c4fed7aea017403eda440ff39296866c628cfe04992bf8',
    'lspm': 'f9f9135155ada88995eca46b1037075e9eebd58e93487c351f84f5fc29176b21',
    'experimental': 'a6b2cebf8904eaf9c42614ed0540b88d2d15322abe837f6c0528b32eef72b131',
    'strict': '03ce8144cd50a830f4f7b976006ee2e053821ee4652e5f85e6f1dddbd1c0b8ef',
}


def load(path: Path, key: str) -> bytes:
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != EXPECTED[key]:
        raise ValueError(f'Unexpected input digest: {key}')
    return data


def lspm_rows(data: bytes) -> dict[str, list[dict[str, str]]]:
    root = ET.fromstring(data)
    ns = {'v': 'http://www.ivoa.net/xml/VOTable/v1.3'}
    fields = root.findall('.//v:FIELD', ns)
    if [f.get('name') for f in fields] != ['hip_name', 'name', 'astrometry_flag', 'tyc_name', 'ascc_name']:
        raise ValueError('Unexpected LSPM fields')
    stream = root.find('.//v:STREAM', ns)
    if stream is None or stream.get('encoding') != 'base64':
        raise ValueError('Missing LSPM binary stream')
    raw = base64.b64decode(stream.text or '', validate=False)
    index = 0
    result: dict[str, list[dict[str, str]]] = {}
    while index < len(raw):
        values = []
        for _ in fields:
            if index + 4 > len(raw):
                raise ValueError('Truncated LSPM field')
            length = struct.unpack_from('>i', raw, index)[0]
            index += 4
            if length < 0 or index + length > len(raw):
                raise ValueError('Invalid LSPM field length')
            values.append(raw[index:index + length].decode('ascii'))
            index += length
        hip, name, flag, tyc, ascc = values
        if flag not in ('A', 'T', 'S', 'O') or not hip.startswith('HIP ') or not name:
            raise ValueError('Invalid LSPM identity or flag')
        result.setdefault(hip, []).append({'name': name, 'flag': flag, 'tyc': tyc, 'ascc': ascc})
    return result


def hip_motions(data: bytes, expected_quality: str) -> dict[str, tuple[float, float]]:
    lines = data.decode('utf-8').splitlines()
    if not lines or lines[0] != f'quality\t{expected_quality}':
        raise ValueError('Unexpected HIP2 quality header')
    result = {}
    for row in csv.reader(lines[1:], delimiter='\t'):
        if len(row) != 9 or row[1] in result:
            raise ValueError('Unexpected HIP2 row')
        pm = (float(row[6]), float(row[7]))
        if not all(math.isfinite(x) for x in pm):
            raise ValueError('Nonfinite HIP2 proper motion')
        result[row[1]] = pm
    return result


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    for key in EXPECTED:
        parser.add_argument('--' + key, required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    inputs = {key: load(getattr(args, key), key) for key in EXPECTED}
    followup = json.loads(inputs['followup'])
    names = {f"HIP {r['hip']}": (r['name'], 'name_only') for r in followup['name_only']}
    names.update({f"HIP {r['hip']}": (r['name'], 'strict_outlier')
                  for r in followup['strict_above_0_1_arcsec']})
    lspm = lspm_rows(inputs['lspm'])
    hip = hip_motions(inputs['experimental'], 'experimental')
    hip.update(hip_motions(inputs['strict'], 'strict'))
    simbad = {}
    for row in csv.DictReader(io.StringIO(inputs['simbad'].decode('utf-8-sig'), newline='')):
        if row['bibcode'] != '2005AJ....129.1483L':
            continue
        identity = row['id']
        if identity in simbad or identity not in names or row['coosystem'] != 'ICRS':
            raise ValueError('Unexpected or duplicate SIMBAD LSPM reference')
        simbad[identity] = (float(row['pmra']), float(row['pmde']))
    if len(simbad) != 21 or set(simbad) != set(lspm) or not set(simbad) <= set(hip):
        raise ValueError('Unexpected reference coverage')
    records = []
    for identity in sorted(simbad):
        a, b = simbad[identity], hip[identity]
        if not all(math.isfinite(x) for x in (*a, *b)):
            raise ValueError('Nonfinite proper motion')
        name, group = names[identity]
        records.append({'name': name, 'hip': identity, 'group': group,
                        'lspm_matches': lspm[identity],
                        'proper_motion_difference_mas_per_year': math.hypot(a[0] - b[0], a[1] - b[1]),
                        'status': 'requires_identity_and_uncertainty_review'})
    result = {'kind': 'LOCAL_DIAGNOSTIC_NOT_CERTIFICATION', 'inputs_sha256': EXPECTED,
              'contract': 'ICRS proper-motion component differences, mas per Julian year; no position or epoch validation',
              'records': records}
    with args.output.open('x', encoding='utf-8', newline='\n') as output:
        json.dump(result, output, indent=2, ensure_ascii=False)
        output.write('\n')


if __name__ == '__main__':
    main()
