// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): verify the modern extended planetary interface.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { mkdtempSync, writeFileSync, unlinkSync, rmdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
const require = createRequire(import.meta.url);
const { PlanetaryEngine, PlanetaryError, LUNAR_POINTS, PLANETS } = require('../index.js');
const synthetic = require('./synthetic.cjs');
const time = jdUt1 => ({jdUt1, deltaTSeconds:64, uncertaintySeconds:2, source:'test'});
const astrometry = {epochTdb:2451545, rightAscensionDeg:90, declinationDeg:20,
  properMotionRaCosDecMasPerYear:10, properMotionDecMasPerYear:-20, parallaxMas:10, radialVelocityKmPerSecond:5};
const fail = code => error => error instanceof PlanetaryError && error.code === code;
function fixture(fn) {
  const dir = mkdtempSync(join(tmpdir(), 'vse-extended-'));
  const file = join(dir, 'fictional.eph');
  try { writeFileSync(file, synthetic()); return fn(file); }
  finally { unlinkSync(file); rmdirSync(dir); }
}
test('modern lunar and star API validates inputs and keeps errors explicit', () => fixture(file => {
  const e = new PlanetaryEngine(file);
  try {
    assert.ok(Object.isFrozen(LUNAR_POINTS));
    const result = e.calculateLunarPointsUt1(['MeanApogee', 'MeanNode'], time(2461355));
    assert.deepEqual(result.positions.map(x => x.target), ['MeanApogee', 'MeanNode']);
    assert.equal(result.epoch.deltaTSource, 'test');
    assert.equal(result.positions[1].ecliptic.latitudeDeg, 0);
    const planets = e.calculateModernPlanetsUt1(['Moon', 'Sun'], time(2461355));
    assert.deepEqual(planets.positions.map(x => x.target), ['Moon', 'Sun']);
    assert.throws(() => e.calculateModernPlanetsUt1(['Moon', 'Moon'], time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateLunarPointsUt1([], time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateLunarPointsUt1(['MeanNode','MeanNode'], time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateLunarPointsUt1(['x'], time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateLunarPointsUt1(['MeanNode'], time(2000000)), fail('OUT_OF_RANGE'));
    assert.throws(() => e.calculateChironUt1(time(2461355)), fail('SPK_REQUIRED'));
    assert.throws(() => e.loadChiron(file), fail('SPK_FILE'));
    assert.throws(() => e.calculateStarUt1({}, true, time(2461355)), fail('INVALID_ARGUMENT'));
    assert.throws(() => e.calculateStarUt1(astrometry, undefined, time(2461355)), fail('INVALID_ARGUMENT'));
    assert.throws(() => e.calculateStarUt1({...astrometry, parallaxMas:0}, true, time(2461355)), fail('CALCULATION'));
    const star = e.calculateStarUt1(astrometry, false, time(2461355));
    assert.equal(star.solarDeflection, false);
    assert.ok(Number.isFinite(star.ecliptic.longitudeDeg));
  } finally { e.close(); }
  assert.throws(() => e.loadChiron(file), fail('ENGINE_CLOSED'));
}));

test('full DE441 computes all four lunar points and a star', {skip: !process.env.DE441_PATH}, () => {
  const e = new PlanetaryEngine(process.env.DE441_PATH);
  try {
    const r = e.calculateLunarPointsUt1(LUNAR_POINTS, time(2451545));
    assert.deepEqual(r.positions.map(p => p.target), LUNAR_POINTS);
    assert.ok(Math.abs(r.positions[0].ecliptic.longitudeDeg - 125) < 2);
    assert.ok(Math.abs(r.positions[1].ecliptic.longitudeDeg - r.positions[0].ecliptic.longitudeDeg) < 2);
    for (const p of r.positions) assert.ok(Number.isFinite(p.equatorial.longitudeDeg));
    const planets = e.calculateModernPlanetsUt1(PLANETS, time(2451545));
    assert.deepEqual(planets.positions.map(p => p.target), PLANETS);
    assert.ok(Math.abs(planets.positions[0].ecliptic.longitudeDeg - 280.37) < 0.02);
    const on = e.calculateStarUt1(astrometry, true, time(2451545));
    const off = e.calculateStarUt1(astrometry, false, time(2451545));
    assert.equal(on.solarDeflection, true);
    assert.notEqual(on.ecliptic.longitudeDeg, off.ecliptic.longitudeDeg);
  } finally { e.close(); }
});
test('real Chiron SPK validates target and retains the previous file after a failed load', {skip: !(process.env.DE441_PATH && process.env.CHIRON_SPK_PATH)}, () => {
  const e = new PlanetaryEngine(process.env.DE441_PATH);
  try {
    e.loadChiron(process.env.CHIRON_SPK_PATH);
    const p = e.calculateChironUt1(time(2451545));
    assert.ok(p.ecliptic.distanceAu > 7 && p.ecliptic.distanceAu < 21);
    assert.ok(Number.isFinite(p.equatorial.longitudeDeg));
    const before = e.calculateChironUt1(time(2451544.99)).ecliptic;
    const after = e.calculateChironUt1(time(2451545.01)).ecliptic;
    const rate = (((after.longitudeDeg - before.longitudeDeg + 540) % 360) - 180) / 0.02;
    assert.ok(Math.abs(rate - p.ecliptic.longitudeRateDegPerTdbDay) < 1e-4);
    assert.throws(() => e.loadChiron(process.env.DE441_PATH), fail('SPK_FILE'));
    assert.equal(e.calculateChironUt1(time(2451545)).ecliptic.longitudeDeg, p.ecliptic.longitudeDeg);
  } finally { e.close(); }
});
