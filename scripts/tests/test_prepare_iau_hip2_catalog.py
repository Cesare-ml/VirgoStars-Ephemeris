# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
import unittest
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from prepare_iau_hip2_catalog import convert, parse_iau


def iau_line(name, hip):
    chars = [' '] * 100
    chars[:len(name)] = name
    chars[90:97] = f'{hip:>7}'
    return ''.join(chars)


class PrepareCatalogTests(unittest.TestCase):
    def test_checked_in_subset_has_expected_identity_and_missing_data(self):
        source = Path(__file__).resolve().parents[2] / 'bindings/planetary-python/python/virgostars_planetary/data/iau_hip2.json'
        raw = source.read_bytes()
        self.assertEqual(hashlib.sha256(raw).hexdigest(), '223cebd1c9b19c0338ece91ec2d338a49503d54f30b30f79f0b8c606aad20599')
        records = json.loads(raw)
        self.assertEqual(len(records), 411)
        self.assertEqual(len({r['identifier'] for r in records}), 411)
        self.assertEqual(sum(r['astrometry'] is not None for r in records), 289)
        self.assertEqual(sum('traditional numerical filter' in r['provenance'] for r in records), 9)
        self.assertTrue(all(not r['aliases'] for r in records))
        self.assertTrue(all(r['astrometry'] is None or r['astrometry']['radial_velocity_km_per_second'] is None for r in records))

    def test_extracts_iau_identities_and_rejects_duplicates(self):
        header = '#Name/ASCII Dec(J2000)\n'
        row = iau_line('Sirius', 32349)
        self.assertEqual(parse_iau(header + row), [('Sirius', 32349)])
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            parse_iau(header + row + '\n' + row)
        with self.assertRaisesRegex(ValueError, 'header'):
            parse_iau(row)

    def test_preserves_missing_astrometry_and_velocity(self):
        identities = [('First', 1), ('Second', 2)]
        text = ('quality\tstrict\nFirst\tHIP 1\t\t2448349.0625\t10\t20\t3\t4\t5\n'
                'Second\tHIP 2\t\t\t\t\t\t\t\n')
        records = convert(text, identities)
        self.assertEqual(records[0]['astrometry']['parallax_mas'], 5)
        self.assertIsNone(records[0]['astrometry']['radial_velocity_km_per_second'])
        self.assertIsNone(records[1]['astrometry'])
        self.assertEqual(records[0]['aliases'], [])
        with self.assertRaisesRegex(ValueError, 'identity'):
            convert(text.replace('HIP 1', 'HIP 99'), identities)
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            convert(text.replace('\t10\t20\t', '\t\t20\t'), identities)
        traditional = convert(text.replace('quality\tstrict', 'quality\ttraditional'), identities, 'traditional')
        self.assertIn('less reliable', traditional[0]['provenance'])


if __name__ == '__main__':
    unittest.main()
