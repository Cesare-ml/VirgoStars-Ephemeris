# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
# Modification (2026-11-29): exercise LSPM component ambiguity and corrupt input.
import base64
import importlib.util
from pathlib import Path
import struct
import unittest


spec = importlib.util.spec_from_file_location('audit_lspm_followup',
    Path(__file__).resolve().parents[1] / 'audit_lspm_followup.py')
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)


def votable(rows, truncate=False):
    raw = b''.join(struct.pack('>i', len(v.encode('ascii'))) + v.encode('ascii')
                   for row in rows for v in row)
    if truncate:
        raw = raw[:-1]
    fields = ''.join(f'<FIELD name="{n}"/>' for n in
                     ('hip_name', 'name', 'astrometry_flag', 'tyc_name', 'ascc_name'))
    encoded = base64.b64encode(raw).decode('ascii')
    return (f'<VOTABLE xmlns="http://www.ivoa.net/xml/VOTable/v1.3"><RESOURCE><TABLE>{fields}'
            f'<DATA><BINARY><STREAM encoding="base64">{encoded}</STREAM></BINARY></DATA>'
            '</TABLE></RESOURCE></VOTABLE>').encode()


class LspmFollowupTests(unittest.TestCase):
    def test_multiple_components_are_retained(self):
        rows = [('HIP 1', 'LSPM A', 'A', '', 'ASCC A'),
                ('HIP 1', 'LSPM B', 'A', '', 'ASCC B')]
        result = audit.lspm_rows(votable(rows))
        self.assertEqual([r['name'] for r in result['HIP 1']], ['LSPM A', 'LSPM B'])

    def test_truncated_binary_is_rejected(self):
        rows = [('HIP 1', 'LSPM A', 'T', 'TYC A', 'ASCC A')]
        with self.assertRaises(ValueError):
            audit.lspm_rows(votable(rows, truncate=True))

    def test_invalid_source_flag_is_rejected(self):
        with self.assertRaises(ValueError):
            audit.lspm_rows(votable([('HIP 1', 'LSPM A', '?', '', '')]))

    def test_hip2_quality_and_duplicate_identity_are_checked(self):
        row = 'Star\tHIP 1\t\t2451545\t1\t2\t3\t4\t5\n'
        self.assertEqual(audit.hip_motions(('quality\texperimental\n' + row).encode(), 'experimental'),
                         {'HIP 1': (3.0, 4.0)})
        with self.assertRaises(ValueError):
            audit.hip_motions(('quality\texperimental\n' + row + row).encode(), 'experimental')
        with self.assertRaises(ValueError):
            audit.hip_motions(('quality\tstrict\n' + row).encode(), 'experimental')


if __name__ == '__main__':
    unittest.main()
