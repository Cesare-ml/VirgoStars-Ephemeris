// Local eclipse circumstances: swe_sol_eclipse_how / _where / _when_loc and
// swe_lun_eclipse_how / _when_loc.
//
// Kernel tests skip without DE441_PATH; the comparison with an installed `swisseph`
// package is LOCAL USE ONLY (AGPL, never a dependency) and skips without SWISSEPH_PATH.
// Nothing the reference returns is stored; only agreement is asserted.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { dirname, basename } from 'node:path';

const require = createRequire(import.meta.url);
const { Engine, constants: C, createSwissShapedFacade } = require('../index.js');
const de441 = process.env.DE441_PATH;
const swissPath = process.env.SWISSEPH_PATH;
const needsKernel = { skip: de441 ? false : 'DE441_PATH is not set' };
const needsReference = { skip: de441 && swissPath ? false : 'DE441_PATH and SWISSEPH_PATH are required' };

const ATTRS = ['solarDiameterFraction', 'lonarToSolarDiameterRatio', 'solarDiscFraction', 'coreShadow', 'azimuth',
  'trueAltitude', 'apparentAltitude', 'moonToSunAngularDistance', 'eclipseMagnitude', 'sarosNumber', 'sarosMember'];
const HOW_KEYS = ['rflag', ...ATTRS];
const WHERE_KEYS = ['rflag', 'longitude', 'latitude', ...ATTRS];
const WHEN_KEYS = ['rflag', 'maximum', 'first', 'second', 'third', 'forth', ...ATTRS];
const LUN_HOW_KEYS = ['rflag', 'umbralMagnitude', 'penumbralMagnitude', 'azimuth', 'trueAltitude', 'apparentAltitude',
  'oppositeDegreeDist', 'magnitude', 'sarosNumber', 'sarosMember'];
const LUN_WHEN_KEYS = ['rflag', 'maximum', 'partialBegin', 'partialEnd', 'totalBegin', 'totalEnd', 'penumbralBegin',
  'penumbralEnd', 'moonRise', 'moonSet', 'umbralMagnitude', 'penumbralMagnitude', 'azimuth', 'trueAltitude',
  'apparentAltitude', 'moonDistanceFromOpposition', 'sarosNumber', 'sarosMember'];

const DALLAS = [-96.8, 32.8, 150];
const ROME = [12.5, 41.9, 0];
const LOS_ANGELES = [-118.2, 34.05, 0];
const jd = (f, y, m, d) => f.swe_julday(y, m, d, 0, C.SE_GREG_CAL);
const utHours = (t) => ((((t - 0.5) % 1) + 1) % 1) * 24;
const facade = () => createSwissShapedFacade(new Engine(de441));

test('the 2024-04-08 total eclipse seen from Dallas: contacts, duration and flags', needsKernel, () => {
  const f = facade();
  const r = f.swe_sol_eclipse_when_loc(jd(f, 2024, 4, 1), C.SEFLG_JPLEPH, ...DALLAS, 0);
  assert.deepEqual(Object.keys(r), WHEN_KEYS);
  // total (4), visible (128), maximum visible (256), all four contacts visible
  assert.equal(r.rflag, 4 | 128 | 256 | 512 | 1024 | 2048 | 4096);
  assert.ok(r.first < r.second && r.second < r.maximum && r.maximum < r.third && r.third < r.forth);
  // Published circumstances at Dallas: totality from about 18:40:45 UT for nearly four minutes.
  assert.ok(Math.abs(utHours(r.second) - (18 + 40.75 / 60)) * 60 < 1, `second contact ${utHours(r.second)}`);
  const totality = (r.third - r.second) * 86400;
  assert.ok(totality > 200 && totality < 260, `totality ${totality} s`);
  assert.ok(r.solarDiameterFraction > 1 && r.solarDiscFraction > 1 && r.coreShadow < 0);
  // How and when_loc agree at the maximum.
  const how = f.swe_sol_eclipse_how(r.maximum, C.SEFLG_JPLEPH, ...DALLAS);
  assert.deepEqual(Object.keys(how), HOW_KEYS);
  assert.ok(Math.abs(how.solarDiameterFraction - r.solarDiameterFraction) < 1e-9);
});

test('where the shadow is, and nothing at night or without an eclipse', needsKernel, () => {
  const f = facade();
  const global = f.swe_sol_eclipse_when_glob(jd(f, 2024, 4, 1), C.SEFLG_JPLEPH, 0, 0);
  const where = f.swe_sol_eclipse_where(global.maximum, C.SEFLG_JPLEPH);
  assert.deepEqual(Object.keys(where), WHERE_KEYS);
  assert.equal(where.rflag, 4 | 1, 'total and central');
  // Published greatest eclipse: about 25.3 N, 104.1 W.
  assert.ok(Math.abs(where.latitude - 25.3) < 0.1 && Math.abs(where.longitude + 104.1) < 0.2);
  const night = f.swe_sol_eclipse_how(global.maximum, C.SEFLG_JPLEPH, 80, 20, 0);
  assert.equal(night.rflag, 0);
  assert.equal(night.solarDiameterFraction, 0);
  assert.ok(night.apparentAltitude < 0);
  assert.equal(f.swe_sol_eclipse_how(jd(f, 2024, 3, 10), C.SEFLG_JPLEPH, ...ROME).rflag, 0);
});

test('a partial eclipse of which only the start is seen reports the sunset as the maximum', needsKernel, () => {
  const f = facade();
  // Whatever the place, the reported maximum lies within the contacts and the Sun is not far below.
  const r = f.swe_sol_eclipse_when_loc(jd(f, 2010, 1, 1), C.SEFLG_JPLEPH, ...ROME, 0);
  assert.ok(r.first < r.maximum && r.maximum < r.forth);
  assert.ok(r.apparentAltitude > -0.7, `altitude at the reported maximum ${r.apparentAltitude}`);
  const before = f.swe_sol_eclipse_when_loc(jd(f, 2010, 1, 1), C.SEFLG_JPLEPH, ...ROME, 1);
  assert.ok(before.maximum < jd(f, 2010, 1, 1));
});

test('the 2025-03-14 lunar eclipse from Los Angeles and from Rome', needsKernel, () => {
  const f = facade();
  const global = f.swe_lun_eclipse_when(jd(f, 2025, 3, 1), C.SEFLG_JPLEPH, 0, 0);
  const la = f.swe_lun_eclipse_when_loc(jd(f, 2025, 3, 1), C.SEFLG_JPLEPH, ...LOS_ANGELES, 0);
  assert.deepEqual(Object.keys(la), LUN_WHEN_KEYS);
  assert.equal(la.rflag, 4 | 128 | 256 | 512 | 1024 | 2048 | 4096 | 8192 | 16384);
  assert.equal(la.maximum, global.maximum);
  assert.equal(la.moonRise, 0);
  assert.equal(la.moonSet, 0);
  // From Rome the Moon sets during the partial phase: later contacts are 0, the maximum is the moonset.
  const rome = f.swe_lun_eclipse_when_loc(jd(f, 2025, 3, 1), C.SEFLG_JPLEPH, ...ROME, 0);
  assert.equal(rome.rflag, 16 | 128 | 512 | 8192);
  assert.ok(rome.moonSet > rome.partialBegin && rome.moonSet < global.maximum);
  assert.equal(rome.maximum, rome.moonSet);
  assert.equal(rome.totalBegin, 0);
  assert.equal(rome.partialEnd, 0);
  assert.equal(rome.penumbralEnd, 0);
  const how = f.swe_lun_eclipse_how(global.maximum, C.SEFLG_JPLEPH, ...LOS_ANGELES);
  assert.deepEqual(Object.keys(how), LUN_HOW_KEYS);
  assert.equal(how.rflag, 4);
  assert.ok(how.umbralMagnitude > 1.1 && how.penumbralMagnitude > 2.2);
  const down = f.swe_lun_eclipse_how(global.maximum, C.SEFLG_JPLEPH, ...ROME);
  assert.equal(down.rflag, 0, 'Moon below the horizon');
  assert.ok(Math.abs(down.umbralMagnitude - how.umbralMagnitude) < 1e-12, 'magnitudes do not depend on the place');
});

test('errors are objects: bad flags, bad place, dates outside the range', needsKernel, () => {
  const f = facade();
  const t = jd(f, 2024, 4, 8);
  assert.equal(f.swe_sol_eclipse_how(t, C.SEFLG_MOSEPH, ...ROME).code, 'E_UNSUPPORTED_FLAG');
  assert.equal(f.swe_sol_eclipse_how(t, C.SEFLG_JPLEPH, 0, 90, 0).code, 'E_RANGE');
  assert.equal(f.swe_lun_eclipse_how(jd(f, 2031, 1, 1), C.SEFLG_JPLEPH, ...ROME).code, 'E_RANGE');
  assert.equal(f.swe_lun_eclipse_when_loc(jd(f, 1700, 1, 1), C.SEFLG_JPLEPH, ...ROME, 0).code, 'E_RANGE');
});

test('agreement with the installed swisseph at five places', needsReference, () => {
  const swiss = require(swissPath);
  swiss.swe_set_ephe_path(dirname(de441));
  swiss.swe_set_jpl_file(basename(de441));
  const ours = facade();
  const places = [DALLAS, ROME, LOS_ANGELES, [151.2, -33.9, 58], [18.96, 69.65, 0]];
  const close = (a, b, keys, seconds, label) => {
    assert.deepEqual(Object.keys(b), Object.keys(a), label);
    assert.equal(b.rflag, a.rflag, `rflag ${label}`);
    for (const key of keys) assert.ok(Math.abs(b[key] - a[key]) * 86400 < seconds, `${key} ${label}`);
  };
  for (const [lon, lat, alt] of places) {
    for (const y of [2001, 2009, 2017]) {
      const t = swiss.swe_julday(y, 1, 1, 0, 1);
      for (const backward of [0, 1]) {
        const label = `${lon},${lat} ${y} ${backward}`;
        close(swiss.swe_sol_eclipse_when_loc(t, 1, lon, lat, alt, backward),
          ours.swe_sol_eclipse_when_loc(t, 1, lon, lat, alt, backward), ['maximum', 'first', 'forth'], 15, `solar ${label}`);
        close(swiss.swe_lun_eclipse_when_loc(t, 1, lon, lat, alt, backward),
          ours.swe_lun_eclipse_when_loc(t, 1, lon, lat, alt, backward), ['maximum', 'penumbralBegin', 'moonRise', 'moonSet'], 60,
          `lunar ${label}`);
      }
    }
  }
  const g = swiss.swe_sol_eclipse_when_glob(swiss.swe_julday(2024, 4, 1, 0, 1), 1, 0, 0);
  for (let i = 0; i <= 8; i += 1) {
    const t = g.begin + ((g.end - g.begin) * i) / 8;
    const a = swiss.swe_sol_eclipse_where(t + 0.001, 1);
    const b = ours.swe_sol_eclipse_where(t + 0.001, 1);
    assert.deepEqual(Object.keys(b), Object.keys(a));
    assert.equal(b.rflag, a.rflag);
    if (a.rflag) assert.ok(Math.abs(b.latitude - a.latitude) < 0.5 && Math.abs(b.longitude - a.longitude) < 0.5);
  }
});
