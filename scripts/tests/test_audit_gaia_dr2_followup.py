# SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_gaia_dr2_followup import GAIA_DR2_EPOCH_JD, candidate_ids


class GaiaDr2FollowupTests(unittest.TestCase):
    def test_associations_are_unambiguous_and_only_for_unmatched(self):
        report = {'name_only': [{'hip': h, 'hip2': {}, 'gaia_diagnostic': None,
                                 'simbad_gaia_diagnostic': None} for h in range(1, 33)]}
        ids = [{'hip_id': 'HIP 1', 'gaia_id': 'Gaia DR2 100'},
               {'hip_id': 'HIP 2', 'gaia_id': 'Gaia DR2 200'},
               {'hip_id': 'HIP 2', 'gaia_id': 'Gaia DR3 300'}]
        self.assertEqual(candidate_ids(report, ids), {'1': '100', '2': '200'})
        with self.assertRaisesRegex(ValueError, 'Ambiguous'):
            candidate_ids(report, ids + [ids[0]])
        report['name_only'][0]['gaia_diagnostic'] = {'matched': True}
        with self.assertRaisesRegex(ValueError, 'candidate count'):
            candidate_ids(report, ids)

    def test_dr2_epoch_is_julian_year_2015_point_5(self):
        self.assertEqual(GAIA_DR2_EPOCH_JD, 2451545.0 + 15.5 * 365.25)


if __name__ == '__main__':
    unittest.main()
