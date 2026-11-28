# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
from copy import deepcopy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_simbad_gaia_followup import augment, numeric_id, rows


def fixture():
    base = {'name_only': [{'hip': h, 'hip2': {}, 'gaia_diagnostic': None} for h in range(1, 123)],
            'strict_above_0_1_arcsec': [{'hip': h} for h in range(123, 129)]}
    bib = [{'id': f'HIP {h}', 'coo_bibcode': 'ref', 'pm_bibcode': 'ref', 'plx_bibcode': ''}
           for h in range(1, 129)]
    ids = [{'hip_id': f'HIP {h}', 'gaia_id': f'Gaia DR3 {h + 1000}'} for h in range(1, 47)]
    gaia = [{'source_id': str(h + 1000), 'ruwe': '2.0', 'pmra': '1', 'pmdec': '2'} for h in range(1, 47)]
    details = [{'hip': str(h), 'separation_arcsec': '0.2', 'assumed_zero_rv': 'true'} for h in range(1, 47)]
    sensitivity = [{'hip': str(h), 'separation_arcsec': '0.08', 'assumed_zero_rv': 'false'} for h in range(1, 47)]
    return base, bib, ids, gaia, details, sensitivity


class SimbadAuditTests(unittest.TestCase):
    def test_join_keeps_unknown_crossmatch_flags_explicit(self):
        data = fixture()
        result = augment(*data)
        match = result['name_only'][0]['simbad_gaia_diagnostic']
        self.assertIsNone(match['gaia_crossmatch_flags'])
        self.assertTrue(match['sensitivity_used_gaia_radial_velocity'])
        self.assertEqual(match['separation_arcsec_sensitivity'], 0.08)
        self.assertIsNone(result['name_only'][46]['simbad_gaia_diagnostic'])

    def test_rejects_ambiguous_or_mismatched_identifiers(self):
        base, bib, ids, gaia, details, sensitivity = fixture()
        with self.assertRaisesRegex(ValueError, 'Ambiguous'):
            augment(deepcopy(base), bib, ids + [ids[0]], gaia, details, sensitivity)
        with self.assertRaisesRegex(ValueError, 'sets'):
            augment(deepcopy(base), bib, ids, gaia[:-1], details, sensitivity)
        with self.assertRaises(ValueError):
            numeric_id('Gaia DR3 not-a-number', 'Gaia DR3 ')
        with self.assertRaisesRegex(ValueError, 'CSV'):
            rows(b'hip,hip\n1,2\n')


if __name__ == '__main__':
    unittest.main()
