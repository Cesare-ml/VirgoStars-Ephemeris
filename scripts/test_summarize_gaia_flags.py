# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars: https://www.virgostars.it/
import hashlib
from pathlib import Path
import tempfile
import unittest

from summarize_gaia_flags import pinned_csv, summarize


class GaiaFlagTests(unittest.TestCase):
    def test_bitmask_and_threshold_boundary(self):
        gaia = [{'original_ext_source_id': '1', 'xm_flag': '72'},
                {'original_ext_source_id': '2', 'xm_flag': '16'},
                {'original_ext_source_id': '3', 'xm_flag': '8'}]
        diagnostic = [{'hip': '1', 'separation_arcsec': '0.2'},
                      {'hip': '2', 'separation_arcsec': '0.3'},
                      {'hip': '3', 'separation_arcsec': '0.1'}]
        result = summarize(gaia, diagnostic, 0.1)
        self.assertEqual(result['above']['total'], 2)
        self.assertEqual(result['above']['two_parameter'], 1)
        self.assertEqual(result['above']['special_gaia_quality_treatment'], 1)
        self.assertEqual(result['above']['any_16_32_64'], 2)
        self.assertEqual(result['at_or_below']['total'], 1)

    def test_rejects_duplicates_unknowns_and_invalid_values(self):
        gaia = [{'original_ext_source_id': '1', 'xm_flag': '8'}]
        diagnostic = [{'hip': '1', 'separation_arcsec': '0.1'}]
        for g, d, t in [(gaia * 2, diagnostic, 0.1), (gaia, diagnostic * 2, 0.1),
                        (gaia, [{'hip': '2', 'separation_arcsec': '1'}], 0.1),
                        (gaia, [{'hip': '1', 'separation_arcsec': 'nan'}], 0.1),
                        (gaia, diagnostic, float('inf'))]:
            with self.subTest(g=g, d=d, t=t), self.assertRaises(ValueError):
                summarize(g, d, t)

    def test_pins_exact_input_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'data.csv'
            data = b'hip,value\n1,2\n'
            path.write_bytes(data)
            self.assertEqual(len(pinned_csv(path, hashlib.sha256(data).hexdigest())), 1)
            with self.assertRaisesRegex(ValueError, 'SHA-256 mismatch'):
                pinned_csv(path, '0' * 64)


if __name__ == '__main__':
    unittest.main()
