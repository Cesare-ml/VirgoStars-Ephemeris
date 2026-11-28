# EXHIBIT A. Common Public Attribution License Version 1.0.
# The contents of this file are subject to the Common Public Attribution License Version 1.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at https://opensource.org/license/CPAL-1.0. The License is based on the Mozilla Public License Version 1.1 but Sections 14 and 15 have been added to cover use of software over a computer network and provide for limited attribution for the Original Developer. In addition, Exhibit A has been modified to be consistent with Exhibit B.
#
# Software distributed under the License is distributed on an "AS IS" basis, WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for the specific language governing rights and limitations under the License.
#
# The Original Code is the original VirgoStars-Ephemeris source code released under CPAL-1.0 by the Initial Developer, excluding third-party programs, data, and other materials licensed separately.
#
# The Original Developer is the Initial Developer.
#
# The Initial Developer of the Original Code is Cesare-ml (VirgoStars project). All portions of the code written by Cesare-ml are Copyright (c) 2026 Cesare-ml. All Rights Reserved.
#
# Contributors retain applicable rights in their own contributions under the terms of this License.
#
# [NOTE: The text of this Exhibit A may differ slightly from the text of the notices in the Source Code files of the Original Code. You should use the text of this Exhibit A rather than the text found in the Original Code Source Code for Your Modifications.]
# SPDX-License-Identifier: CPAL-1.0
# Modification (2026-11-28): Python test fixture adapted from first_sky_synthetic_pipeline.rs.
"""Offline binding tests against an installed Python planetary package."""
import math
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest

import virgostars_planetary as v


def fixture():
    """Fictional Cartesian test data; contains no real ephemeris coefficients."""
    data = bytearray(3000 * 3)
    data[:29] = b"JPL Planetary Ephemeris DE441"
    def f64(offset, value): struct.pack_into("<d", data, offset, value)
    def i32(offset, value): struct.pack_into("<i", data, offset, value)
    first, last = 2461344.5, 2461376.5
    f64(2652, first); f64(2660, last); f64(2668, 32); f64(2688, 81); i32(2840, 441)
    states = [[110e6,100e6,13e6],[90e6,-30e6,8e6],[150e6,1e6,-.5e6],
              [220e6,80e6,-20e6],[530e6,200e6,20e6],[1100e6,-400e6,100e6],
              [2500e6,800e6,-100e6],[4400e6,-1200e6,300e6],[5000e6,800e6,-200e6],
              [384400,12000,-8000],[0,0,0]]
    for index, xyz in enumerate(states):
        pointer = 3 + index * 3
        offset = 2696 + index * 12
        i32(offset, pointer); i32(offset + 4, 1); i32(offset + 8, 1)
        for axis, value in enumerate(xyz): f64(6000 + (pointer - 1 + axis) * 8, value)
    i32(2844, 373); i32(2848, 1); i32(2852, 1)
    f64(6000, first); f64(6008, last)
    return data


class PlanetaryTests(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="vse-python-"))
        self.file = self.tmp / "fictional.eph"
        self.file.write_bytes(fixture())
        self.engine = v.PlanetaryEngine(self.file)

    def tearDown(self):
        self.engine.close()
        self.file.unlink()
        self.tmp.rmdir()

    def calc(self, targets=v.PLANETS, jd=2461355, **overrides):
        options = dict(jd_ut1=jd, delta_t_seconds=64, uncertainty_seconds=2, source="test reference")
        options.update(overrides)
        return self.engine.calculate_ut1(targets, **options)

    def failure(self, code, **kwargs):
        with self.assertRaises(v.PlanetaryError) as result: self.calc(**kwargs)
        self.assertEqual(result.exception.code, code)
        return result.exception

    def test_order_units_provenance_and_close(self):
        result = self.calc(["PlutoBarycenter", "Moon", "Sun"])
        self.assertEqual([p["target"] for p in result["positions"]], ["PlutoBarycenter", "Moon", "Sun"])
        self.assertEqual(result["epoch"]["delta_t_source"], "test reference")
        self.assertTrue(all(math.isfinite(p["ecliptic_longitude_deg"]) for p in result["positions"]))
        self.engine.close(); self.engine.close()
        self.failure("ENGINE_CLOSED")

    def test_errors_do_not_return_partial_results(self):
        self.failure("INVALID_TARGETS", targets=[])
        self.failure("INVALID_TARGETS", targets=["Sun", "Sun"])
        self.failure("INVALID_TARGETS", targets=["Earth"])
        self.failure("INVALID_SOURCE", source=" ")
        self.failure("INVALID_TIME", delta_t_seconds=float("nan"))
        self.failure("INVALID_TIME", uncertainty_seconds=-1)
        self.failure("INVALID_TIME", jd=True)
        self.failure("OUT_OF_RANGE", jd=1e9)
        error = self.failure("CALCULATION", targets=["Moon", "Sun"], jd=2451545)
        self.assertEqual(error.target, "Moon")
        with self.assertRaises(v.PlanetaryError) as error: v.PlanetaryEngine(self.file.parent / "missing.eph")
        self.assertEqual(error.exception.code, "EPHEMERIS_FILE")

    @unittest.skipUnless(os.environ.get("DE441_PATH") and os.environ.get("RUST_REFERENCE_MANIFEST"),
                         "full DE441 and Rust reference are optional")
    def test_full_de441_exact_field_parity_with_rust(self):
        numeric = ("ecliptic_longitude_deg", "ecliptic_latitude_deg", "distance_au", "right_ascension_deg",
                   "declination_deg", "compatibility_longitude_deg_per_tdb_day", "compatibility_latitude_deg_per_tdb_day",
                   "compatibility_distance_au_per_tdb_day")
        with v.PlanetaryEngine(os.environ["DE441_PATH"]) as engine:
            for jd in (1500000, 2451545, 3000000):
                result = engine.calculate_ut1(v.PLANETS, jd_ut1=jd, delta_t_seconds=64,
                                              uncertainty_seconds=2, source="test reference")
                run = subprocess.run(["cargo", "run", "--quiet", "--locked", "--offline", "--manifest-path",
                                      os.environ["RUST_REFERENCE_MANIFEST"], "--example", "reference", "--", str(jd)],
                                     text=True, capture_output=True, check=True)
                lines = [line.split(",") for line in run.stdout.strip().splitlines()]
                self.assertEqual(result["epoch"]["jd_tt"], float(lines[0][1]))
                for position, row in zip(result["positions"], lines[1:]):
                    self.assertEqual(position["target"], row[0])
                    for key, value in zip(numeric, row[1:9]): self.assertEqual(position[key], float(value))
                    self.assertEqual(position["radial_correction_applied"], row[9] == "true")


if __name__ == "__main__": unittest.main()
