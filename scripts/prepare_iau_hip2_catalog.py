#!/usr/bin/env python3
# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
# Modification (2026-11-28): build a separately attributed IAU/HIP2 catalog.
"""Build named HIP2 records from explicitly supplied, hash-pinned source files.

IAU-CSN supplies names and HIP identifiers. HIP2 supplies the astrometry. This
tool does not incorporate Swiss/NEC aliases or measured radial velocities.
An input digest authenticates bytes, not data rights or scientific quality.
"""
from __future__ import annotations
import hashlib
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
IAU_SHA = '84fac0c90f1b19abc491c2793469e0caa7b003ad1bc93a790ca41147010d0eb0'
HIP2_SHA = 'c45d6325bd59dd691764af173a9702e543804a2b6c1d9fea59210e8332e50a4a'
FIELDS = ('epoch_tdb', 'right_ascension_deg', 'declination_deg',
          'proper_motion_ra_cos_dec_mas_per_year', 'proper_motion_dec_mas_per_year', 'parallax_mas')
PROVENANCE = ('IAU-CSN 2022 name/HIP; Hipparcos I/311 new reduction; strict numerical filter; '
              'linear astrometry; radial velocity unavailable; individual validation not implied')
# The maintainer previously approved the less restrictive policy only for
# these nine named entries after a 16-star local comparison. See
# docs/MVP1_FIXED_STARS_2026-11-16.md. Never apply it to other entries.
TRADITIONAL = {'Aldebaran': 21421, 'Algol': 14576, 'Antares': 80763, 'Arcturus': 69673,
               'Betelgeuse': 27989, 'Capella': 24608, 'Procyon': 37279, 'Spica': 65474, 'Vega': 91262}


def pinned(path: Path, expected: str) -> bytes:
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f'source hash mismatch: {path.name}')
    return data


def parse_iau(text: str) -> list[tuple[str, int]]:
    if '#Name/ASCII' not in text or 'Dec(J2000)' not in text:
        raise ValueError('unexpected IAU-CSN header')
    rows = []
    names, hips = set(), set()
    for line in text.splitlines():
        if not line.strip() or line.startswith(('#', '$')):
            continue
        if len(line) < 97:
            raise ValueError('truncated IAU-CSN row')
        name, hip = line[:18].strip(), line[90:97].strip()
        if not name or any(ord(c) < 32 for c in name) or not re.fullmatch(r'_|[0-9]+', hip):
            raise ValueError('invalid IAU name or HIP identifier')
        if hip == '_':
            continue
        hip_number = int(hip)
        if hip_number <= 0 or hip_number in hips or name.casefold() in names:
            raise ValueError('duplicate or invalid IAU identity')
        names.add(name.casefold())
        hips.add(hip_number)
        rows.append((name, hip_number))
    if not rows:
        raise ValueError('empty IAU identity set')
    return rows


def convert(output: str, identities: list[tuple[str, int]], quality: str = 'strict') -> list[dict]:
    lines = output.splitlines()
    if quality not in ('strict', 'traditional') or not lines or lines[0] != f'quality\t{quality}' or len(lines) != len(identities) + 1:
        raise ValueError('unexpected HIP2 export')
    records = []
    for line, (name, hip) in zip(lines[1:], identities):
        values = line.split('\t')
        if len(values) != 9 or values[:3] != [name, f'HIP {hip}', '']:
            raise ValueError('HIP2 export identity or velocity mismatch')
        parts = values[3:]
        if any(parts) and not all(parts):
            raise ValueError('incomplete HIP2 astrometry')
        astrometry = None
        if all(parts):
            numeric = [float(x) for x in parts]
            if not all(math.isfinite(x) for x in numeric):
                raise ValueError('nonfinite HIP2 astrometry')
            astrometry = dict(zip(FIELDS, numeric))
            astrometry['radial_velocity_km_per_second'] = None
        provenance = PROVENANCE if quality == 'strict' else PROVENANCE.replace('strict numerical filter',
                     'traditional numerical filter, approved for this star; less reliable HIP2 solution')
        records.append({'name': name, 'identifier': f'HIP {hip}', 'aliases': [],
                        'provenance': provenance, 'astrometry': astrometry})
    return records


def main() -> None:
    if len(sys.argv) != 4:
        raise SystemExit('Usage: python scripts/prepare_iau_hip2_catalog.py <IAU-CSN-2022.txt> <hip2.dat> <new-output.json>')
    iau, hip2, output = map(Path, sys.argv[1:])
    identities = parse_iau(pinned(iau, IAU_SHA).decode('utf-8-sig'))
    hip_data = pinned(hip2, HIP2_SHA)
    if len(identities) != 411:
        raise ValueError('unexpected IAU source identity count')
    # The Rust reader validates every HIP2 row and rejects missing requested
    # IDs. Keep a name-only entry when an IAU identifier is absent from HIP2.
    hip_lines = hip_data.splitlines()
    hips = {int(line[:6]) for line in hip_lines}
    if len(hips) != len(hip_lines):
        raise ValueError('duplicate HIP2 identity')
    present = [(name, hip) for name, hip in identities if hip in hips]
    with tempfile.TemporaryDirectory(prefix='iau-hip2-', dir=output.parent) as directory:
        seed = Path(directory) / 'identities.tsv'
        seed.write_text(''.join(f'{name}\tHIP {hip}\t\n' for name, hip in present), encoding='utf-8', newline='\n')
        result = subprocess.run(['cargo', 'run', '--quiet', '--locked', '--offline', '-p', 'virgostars-planetary',
                                 '--example', 'export_local_star_catalog', '--', str(seed), str(hip2), 'strict'],
                                cwd=ROOT, check=True, text=True, stdout=subprocess.PIPE, encoding='utf-8')
        traditional = [(name, hip) for name, hip in present if TRADITIONAL.get(name) == hip]
        if len(traditional) != len(TRADITIONAL):
            raise ValueError('approved traditional identities do not match IAU/HIP2 sources')
        seed.write_text(''.join(f'{name}\tHIP {hip}\t\n' for name, hip in traditional), encoding='utf-8', newline='\n')
        extra = subprocess.run(['cargo', 'run', '--quiet', '--locked', '--offline', '-p', 'virgostars-planetary',
                                '--example', 'export_local_star_catalog', '--', str(seed), str(hip2), 'traditional'],
                               cwd=ROOT, check=True, text=True, stdout=subprocess.PIPE, encoding='utf-8')
    by_hip = {r['identifier']: r for r in convert(result.stdout, present)}
    for record in convert(extra.stdout, traditional, 'traditional'):
        if record['astrometry'] is None or by_hip[record['identifier']]['astrometry'] is not None:
            raise ValueError('unexpected traditional filter result')
        by_hip[record['identifier']] = record
    records = [by_hip.get(f'HIP {hip}', {'name': name, 'identifier': f'HIP {hip}', 'aliases': [],
                                        'provenance': PROVENANCE + '; HIP2 record absent', 'astrometry': None})
               for name, hip in identities]
    with output.open('x', encoding='utf-8', newline='\n') as stream:
        json.dump(records, stream, ensure_ascii=False, indent=2, allow_nan=False)
        stream.write('\n')
    print(f'{len(records)} IAU names; {sum(r["astrometry"] is not None for r in records)} have HIP2 astrometry (including nine approved traditional solutions)')


if __name__ == '__main__':
    main()
