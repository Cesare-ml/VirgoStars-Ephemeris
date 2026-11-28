#!/usr/bin/env python3
# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
# Modification (2026-11-28): examine local Gaia DR2 follow-up candidates.
"""Local single-epoch Gaia DR2 diagnostic using independently supplied PyERFA."""
from __future__ import annotations
import argparse
import json
import math
from pathlib import Path

from audit_simbad_gaia_followup import numeric_id, read_pinned, rows, unique_by
from audit_iau_unavailable import separation_arcsec

EXPECTED = {
    'base': '5b42bfa83f6d5551672d13058a9f78da5a766f54804124120724d5755230bf24',
    'identifiers': '78fbd4328170f79b4885e6b8af8cdb4c473bf8583ae6687ddc316122a905ad77',
    'gaia_dr2': '5e4dd753d8c5db9d353ddb6c88f3a406034fbc95b998aff35bd13e5aec571f03',
    'hip2': 'c45d6325bd59dd691764af173a9702e543804a2b6c1d9fea59210e8332e50a4a',
}
HIP_EPOCH_JD = 2448349.0625
GAIA_DR2_EPOCH_JD = 2457206.375  # J2015.5 TCB; numeric JD approximated as TDB.


def candidate_ids(report: dict, identifiers: list[dict]) -> dict[str, str]:
    candidates = {str(r['hip']) for r in report['name_only'] if r['hip2'] is not None
                  and r['gaia_diagnostic'] is None and r['simbad_gaia_diagnostic'] is None}
    if len(candidates) != 32:
        raise ValueError('Unexpected DR3-unmatched candidate count')
    matches = {}
    for row in identifiers:
        if not row['gaia_id'].startswith('Gaia DR2 '):
            continue
        hip = numeric_id(row['hip_id'], 'HIP ')
        if hip not in candidates:
            continue
        source = numeric_id(row['gaia_id'], 'Gaia DR2 ')
        if hip in matches or source in matches.values():
            raise ValueError('Ambiguous DR2 association')
        matches[hip] = source
    if len(matches) != 2:
        raise ValueError('Unexpected DR2 association count')
    return matches


def compare(report: dict, ids: list[dict], gaia: list[dict], hip2: bytes, erfa) -> dict:
    matches = candidate_ids(report, ids)
    stars = {str(r['hip']): r['name'] for r in report['name_only']}
    data = unique_by(gaia, 'source_id')
    if set(data) != set(matches.values()):
        raise ValueError('Gaia DR2 source set differs from the associations')
    lines = hip2.decode('ascii').splitlines()
    if len(lines) != 117955:
        raise ValueError('Unexpected HIP2 record count')
    found = {}
    for line in lines:
        if len(line) != 276:
            raise ValueError('Unexpected HIP2 record length')
        hip = str(int(line[:6]))
        if hip in matches:
            if hip in found:
                raise ValueError('Duplicate HIP2 record')
            found[hip] = tuple(float(line[a:b]) for a, b in ((15, 28), (29, 42), (51, 59), (60, 68), (43, 50)))
    if set(found) != set(matches):
        raise ValueError('Missing HIP2 record')
    result = []
    mas = math.pi / (180 * 3600 * 1000)
    for hip, source in sorted(matches.items()):
        ra, dec, pmra, pmdec, parallax = found[hip]
        if parallax <= 0 or abs(math.cos(dec)) < 1e-12:
            raise ValueError('Invalid parallax or polar singularity')
        # HIP2 reports μα*, whereas ERFA pmsafe accepts dα/dt.
        position = erfa.pmsafe(ra, dec, pmra * mas / math.cos(dec), pmdec * mas, parallax / 1000,
                               0.0, HIP_EPOCH_JD, 0.0, GAIA_DR2_EPOCH_JD, 0.0)
        source_row = data[source]
        delta = separation_arcsec(math.degrees(position[0]), math.degrees(position[1]),
                                  float(source_row['ra']), float(source_row['dec']))
        if not math.isfinite(delta):
            raise ValueError('Invalid angular separation')
        result.append({'name': stars[hip], 'hip': int(hip), 'separation_arcsec': delta,
                       'gaia_dr2_pm_available': bool(source_row['pmra'] and source_row['pmdec']),
                       'gaia_dr2_parallax_available': bool(source_row['parallax']),
                       'gaia_dr2_astrometric_params_solved': int(source_row['astrometric_params_solved'])})
    return {'kind': 'LOCAL_DIAGNOSTIC_NOT_CERTIFICATION', 'inputs_sha256': EXPECTED,
            'epoch': 'J2015.5 TCB approximated as equal numeric TDB JD',
            'radial_velocity': 'assumed zero; no measurement supplied', 'records': result}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    for key in EXPECTED:
        parser.add_argument('--' + key.replace('_', '-'), required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    import erfa  # Optional local validation dependency; not a runtime dependency.
    data = {key: read_pinned(getattr(args, key), value) for key, value in EXPECTED.items()}
    result = compare(json.loads(data['base']), rows(data['identifiers']), rows(data['gaia_dr2']), data['hip2'], erfa)
    result['pyerfa_version'] = erfa.__version__
    with args.output.open('x', encoding='utf8', newline='\n') as file:
        json.dump(result, file, ensure_ascii=False, indent=2, allow_nan=False)
        file.write('\n')
    print(f"Local DR2 diagnostic: {len(result['records'])} associations; not a certification")


if __name__ == '__main__':
    main()
