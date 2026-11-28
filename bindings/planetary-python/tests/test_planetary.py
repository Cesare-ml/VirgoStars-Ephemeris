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
import json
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

    def test_builtin_iau_hip2_catalog(self):
        catalog = v.StarCatalog.builtin()
        self.assertEqual(len(catalog), 411)
        from importlib.resources import files
        records = json.loads(files("virgostars_planetary").joinpath("data", "iau_hip2.json").read_text(encoding="utf-8"))
        for record in records:
            self.assertEqual(catalog.lookup(record["name"])["identifier"], record["identifier"])
            self.assertEqual(catalog.lookup(record["identifier"])["name"], record["name"])
            self.assertEqual(catalog.lookup(record["name"])["astrometry"], record["astrometry"])
        self.assertEqual(catalog.lookup("Regulus")["identifier"], "HIP 49669")
        self.assertEqual(catalog.lookup("HIP 32349")["name"], "Sirius")
        self.assertIn("traditional numerical filter", catalog.lookup("Vega")["provenance"])
        self.assertIsNotNone(catalog.lookup("Vega")["astrometry"])
        self.assertIsNone(catalog.lookup("Alula Australis")["astrometry"])
        self.assertIsNone(catalog.lookup("Regulus")["astrometry"]["radial_velocity_km_per_second"])
        time = dict(jd_ut1=2461355, delta_t_seconds=64, uncertainty_seconds=2, source="test")
        with self.assertRaises(v.PlanetaryError) as missing:
            catalog.calculate_ut1(self.engine, "Regulus", missing_velocity="reject", solar_deflection=False, **time)
        self.assertEqual(missing.exception.code, "MISSING_RADIAL_VELOCITY")
        result = catalog.calculate_ut1(self.engine, "Regulus", missing_velocity="assume_zero", solar_deflection=False, **time)
        self.assertTrue(result["radial_velocity_assumed_zero"])

    def test_explicit_star_catalog_search_and_calculation(self):
        exported = {}
        exec("from virgostars_planetary import *", exported)
        self.assertIs(exported["StarCatalog"], v.StarCatalog)
        self.assertTrue({"CatalogAstrometry", "StarRecord", "CatalogPosition"}.issubset(exported))
        astrometry = {"epoch_tdb": 2451545, "right_ascension_deg": 90, "declination_deg": 20,
                      "proper_motion_ra_cos_dec_mas_per_year": 10, "proper_motion_dec_mas_per_year": -20,
                      "parallax_mas": 10}
        records = [{"name": "Fictional", "identifier": "FIC 1", "aliases": ["shared"],
                    "provenance": "synthetic", "astrometry": astrometry},
                   {"name": "Other", "identifier": "FIC 2", "aliases": ["shared"], "provenance": "synthetic"}]
        catalog = v.StarCatalog(records)
        self.assertEqual(len(catalog), 2)
        self.assertEqual(catalog.lookup(" fic 1 ")["name"], "Fictional")
        self.assertEqual(len(catalog.candidates("SHARED")), 2)
        for name, code in (("shared", "STAR_AMBIGUOUS"), ("unknown", "STAR_NOT_FOUND")):
            with self.assertRaises(v.PlanetaryError) as error:
                catalog.lookup(name)
            self.assertEqual(error.exception.code, code)
        with self.assertRaises(v.PlanetaryError) as error:
            v.StarCatalog(records + [records[0]])
        self.assertEqual(error.exception.code, "INVALID_CATALOG")
        time = dict(jd_ut1=2461355, delta_t_seconds=64, uncertainty_seconds=2, source="test")
        for name, code in (("Other", "MISSING_ASTROMETRY"), ("Fictional", "MISSING_RADIAL_VELOCITY")):
            with self.assertRaises(v.PlanetaryError) as error:
                catalog.calculate_ut1(self.engine, name, missing_velocity="reject", solar_deflection=False, **time)
            self.assertEqual(error.exception.code, code)
        result = catalog.calculate_ut1(self.engine, "Fictional", missing_velocity="assume_zero", solar_deflection=False, **time)
        self.assertTrue(result["radial_velocity_assumed_zero"])
        self.assertTrue(math.isfinite(result["position"]["ecliptic"]["longitude_deg"]))

    @unittest.skipUnless(os.environ.get("DE441_PATH") and os.environ.get("NODE_PLANETARY_MODULE"),
                         "real DE441 and local Node module are optional")
    def test_builtin_catalog_node_python_real_de441_parity(self):
        catalog = v.StarCatalog.builtin()
        engine = v.PlanetaryEngine(os.environ["DE441_PATH"])
        try:
            results = [catalog.calculate_ut1(engine, name, missing_velocity="assume_zero", solar_deflection=False,
                       jd_ut1=2451545, delta_t_seconds=64, uncertainty_seconds=2, source="test")
                       for name in ("Regulus", "Vega")]
        finally:
            engine.close()
        script = """
const {StarCatalog,PlanetaryEngine}=require(process.env.NODE_PLANETARY_MODULE);
const c=StarCatalog.builtin(), e=new PlanetaryEngine(process.env.DE441_PATH);
const r=['Regulus','Vega'].map(n=>c.calculateUt1(e,n,'assumeZero',false,
 {jdUt1:2451545,deltaTSeconds:64,uncertaintySeconds:2,source:'test'}));
e.close(); console.log(JSON.stringify(r));
"""
        node = json.loads(subprocess.run(["node", "-e", script], check=True, capture_output=True, text=True).stdout)
        for py_result, node_result in zip(results, node):
            self.assertEqual(py_result["identifier"], node_result["identifier"])
            self.assertTrue(py_result["radial_velocity_assumed_zero"])
            self.assertTrue(node_result["radialVelocityAssumedZero"])
            for py, js in (("longitude_deg", "longitudeDeg"), ("latitude_deg", "latitudeDeg"),
                           ("distance_au", "distanceAu"), ("longitude_rate_deg_per_tdb_day", "longitudeRateDegPerTdbDay"),
                           ("latitude_rate_deg_per_tdb_day", "latitudeRateDegPerTdbDay"),
                           ("distance_rate_au_per_tdb_day", "distanceRateAuPerTdbDay")):
                self.assertEqual(py_result["position"]["ecliptic"][py], node_result["position"]["ecliptic"][js])

    @unittest.skipUnless(os.environ.get("DE441_PATH") and os.environ.get("NODE_PLANETARY_MODULE"),
                         "real DE441 and local Node module are optional")
    def test_catalog_node_python_real_de441_parity(self):
        astrometry = {"epoch_tdb": 2451545, "right_ascension_deg": 90, "declination_deg": 20,
                      "proper_motion_ra_cos_dec_mas_per_year": 10, "proper_motion_dec_mas_per_year": -20,
                      "parallax_mas": 10}
        catalog = v.StarCatalog([{"name": "Test", "identifier": "FIC 1", "aliases": ["test alias"],
                                  "provenance": "synthetic", "astrometry": astrometry}])
        engine = v.PlanetaryEngine(os.environ["DE441_PATH"])
        try:
            result = catalog.calculate_ut1(engine, "TEST ALIAS", missing_velocity="assume_zero", solar_deflection=False,
                                           jd_ut1=2451545, delta_t_seconds=64, uncertainty_seconds=2, source="test")
        finally:
            engine.close()
        script = """
const {StarCatalog,PlanetaryEngine}=require(process.env.NODE_PLANETARY_MODULE);
const c=new StarCatalog([{name:'Test',identifier:'FIC 1',aliases:['test alias'],provenance:'synthetic',
 astrometry:{epochTdb:2451545,rightAscensionDeg:90,declinationDeg:20,properMotionRaCosDecMasPerYear:10,
 properMotionDecMasPerYear:-20,parallaxMas:10}}]);
const e=new PlanetaryEngine(process.env.DE441_PATH);
const r=c.calculateUt1(e,'TEST ALIAS','assumeZero',false,
 {jdUt1:2451545,deltaTSeconds:64,uncertaintySeconds:2,source:'test'});
e.close(); console.log(JSON.stringify(r));
"""
        node = json.loads(subprocess.run(["node", "-e", script], check=True, capture_output=True, text=True).stdout)
        self.assertEqual(result["identifier"], node["identifier"])
        self.assertEqual(result["radial_velocity_assumed_zero"], node["radialVelocityAssumedZero"])
        for py, js in (("longitude_deg", "longitudeDeg"), ("latitude_deg", "latitudeDeg"),
                       ("distance_au", "distanceAu"), ("longitude_rate_deg_per_tdb_day", "longitudeRateDegPerTdbDay"),
                       ("latitude_rate_deg_per_tdb_day", "latitudeRateDegPerTdbDay"),
                       ("distance_rate_au_per_tdb_day", "distanceRateAuPerTdbDay")):
            self.assertEqual(result["position"]["ecliptic"][py], node["position"]["ecliptic"][js])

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

    def test_extended_synthetic_and_errors(self):
        t = dict(jd_ut1=2461355, delta_t_seconds=64, uncertainty_seconds=2, source="test")
        result = self.engine.calculate_lunar_points_ut1(["MeanApogee", "MeanNode"], **t)
        self.assertEqual([p["target"] for p in result["positions"]], ["MeanApogee", "MeanNode"])
        self.assertEqual(result["positions"][1]["ecliptic"]["latitude_deg"], 0)
        planets = self.engine.calculate_modern_planets_ut1(["Moon", "Sun"], **t)
        self.assertEqual([p["target"] for p in planets["positions"]], ["Moon", "Sun"])
        for points, code in (([], "INVALID_TARGETS"), (["MeanNode", "MeanNode"], "INVALID_TARGETS"), (["unknown"], "INVALID_TARGETS")):
            with self.assertRaises(v.PlanetaryError) as error:
                self.engine.calculate_lunar_points_ut1(points, **t)
            self.assertEqual(error.exception.code, code)
        with self.assertRaises(v.PlanetaryError) as error: self.engine.calculate_chiron_ut1(**t)
        self.assertEqual(error.exception.code, "SPK_REQUIRED")
        with self.assertRaises(v.PlanetaryError) as error: self.engine.load_chiron(self.file)
        self.assertEqual(error.exception.code, "SPK_FILE")
        star = dict(epoch_tdb=2451545, right_ascension_deg=90, declination_deg=20,
                    proper_motion_ra_cos_dec_mas_per_year=10, proper_motion_dec_mas_per_year=-20,
                    parallax_mas=10, radial_velocity_km_per_second=5)
        position = self.engine.calculate_star_ut1(star, solar_deflection=False, **t)
        self.assertTrue(math.isfinite(position["ecliptic"]["longitude_deg"]))
        self.assertFalse(position["solar_deflection"])
        with self.assertRaises(v.PlanetaryError) as error:
            self.engine.calculate_star_ut1({**star, "parallax_mas": 0}, solar_deflection=True, **t)
        self.assertEqual(error.exception.code, "CALCULATION")

    @unittest.skipUnless(os.environ.get("DE441_PATH") and os.environ.get("CHIRON_SPK_PATH") and
                         os.environ.get("PLANETARY_NODE_MODULE"), "DE441, Chiron SPK and Node module are optional")
    def test_extended_real_data_match_node_fields(self):
        star = dict(epoch_tdb=2451545, right_ascension_deg=90, declination_deg=20,
                    proper_motion_ra_cos_dec_mas_per_year=10, proper_motion_dec_mas_per_year=-20,
                    parallax_mas=10, radial_velocity_km_per_second=5)
        t = dict(jd_ut1=2451545, delta_t_seconds=64, uncertainty_seconds=2, source="test")
        script = r'''const m=require(process.env.PLANETARY_NODE_MODULE); const e=new m.PlanetaryEngine(process.env.DE441_PATH);
const t={jdUt1:2451545,deltaTSeconds:64,uncertaintySeconds:2,source:'test'};
const s={epochTdb:2451545,rightAscensionDeg:90,declinationDeg:20,properMotionRaCosDecMasPerYear:10,
properMotionDecMasPerYear:-20,parallaxMas:10,radialVelocityKmPerSecond:5};
e.loadChiron(process.env.CHIRON_SPK_PATH); console.log(JSON.stringify([e.calculateLunarPointsUt1(m.LUNAR_POINTS,t),
e.calculateChironUt1(t),e.calculateStarUt1(s,true,t),e.calculateModernPlanetsUt1(m.PLANETS,t)])); e.close();'''
        node = json.loads(subprocess.run(["node", "-e", script], check=True, capture_output=True, text=True).stdout)
        with v.PlanetaryEngine(os.environ["DE441_PATH"]) as engine:
            engine.load_chiron(os.environ["CHIRON_SPK_PATH"])
            lunar = engine.calculate_lunar_points_ut1(v.LUNAR_POINTS, **t)
            chiron = engine.calculate_chiron_ut1(**t)
            stellar = engine.calculate_star_ut1(star, solar_deflection=True, **t)
            planets = engine.calculate_modern_planets_ut1(v.PLANETS, **t)
            fields = (("longitude_deg", "longitudeDeg"), ("latitude_deg", "latitudeDeg"), ("distance_au", "distanceAu"),
                      ("longitude_rate_deg_per_tdb_day", "longitudeRateDegPerTdbDay"),
                      ("latitude_rate_deg_per_tdb_day", "latitudeRateDegPerTdbDay"),
                      ("distance_rate_au_per_tdb_day", "distanceRateAuPerTdbDay"))
            def compare(a, b):
                for py, js in fields: self.assertEqual(a[py], b[js])
            for p, q in zip(lunar["positions"], node[0]["positions"]):
                self.assertEqual(p["target"], q["target"])
                compare(p["ecliptic"], q["ecliptic"]); compare(p["equatorial"], q["equatorial"])
            compare(chiron["ecliptic"], node[1]["ecliptic"]); compare(chiron["equatorial"], node[1]["equatorial"])
            compare(stellar["ecliptic"], node[2]["ecliptic"])
            for p, q in zip(planets["positions"], node[3]["positions"]):
                self.assertEqual(p["target"], q["target"])
                compare(p["ecliptic"], q["ecliptic"]); compare(p["equatorial"], q["equatorial"])
            self.assertTrue(stellar["solar_deflection"])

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
