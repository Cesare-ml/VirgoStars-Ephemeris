# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
import hashlib
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_iau_unavailable import diagnostics, read_pinned, read_rows, separation_arcsec


class FollowupAuditTests(unittest.TestCase):
    def test_spherical_distance_wraps_and_rejects_bad_catalog_pairs(self):
        self.assertAlmostEqual(separation_arcsec(359.999, 0, 0.001, 0), 7.2, places=7)
        original = {'1': {'separation_arcsec': '0.3', 'assumed_zero_rv': 'true'}}
        sensitivity = {'1': {'separation_arcsec': '0.08', 'assumed_zero_rv': 'false'}}
        source = {'1': {'xm_flag': '72', 'ruwe': '1.1'}}
        result = diagnostics(original, sensitivity, source)['1']
        self.assertTrue(result['sensitivity_used_gaia_radial_velocity'])
        self.assertEqual(result['gaia_xm_flag'], 72)
        with self.assertRaisesRegex(ValueError, 'identity sets'):
            diagnostics(original, {}, source)
        with self.assertRaisesRegex(ValueError, 'angular separation'):
            diagnostics(original, {'1': {'separation_arcsec': 'nan', 'assumed_zero_rv': 'false'}}, source)
        with self.assertRaisesRegex(ValueError, 'radial velocity'):
            diagnostics({'1': {'separation_arcsec': '0.3', 'assumed_zero_rv': 'false'}}, sensitivity, source)

    def test_csv_identities_and_digest_are_checked(self):
        rows = b'hip,value\n1,2\n'
        self.assertEqual(read_rows(rows, 'hip')['1']['value'], '2')
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            read_rows(b'hip,value\n1,2\n1,3\n', 'hip')
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'x.csv'
            path.write_bytes(rows)
            self.assertEqual(read_pinned(path, hashlib.sha256(rows).hexdigest()), rows)
            with self.assertRaisesRegex(ValueError, 'digest'):
                read_pinned(path, '0' * 64)


if __name__ == '__main__':
    unittest.main()
