// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): exercise an npm-installed package in a fresh consumer.
'use strict';
const assert = require('node:assert/strict');
const { PlanetaryEngine, PlanetaryError, PLANETS, LUNAR_POINTS } = require('virgostars-planetary-node');
const engine = new PlanetaryEngine(process.env.DE441_PATH);
const t = {jdUt1:2451545, deltaTSeconds:64, uncertaintySeconds:2, source:'synthetic install check'};
const result = engine.calculateUt1(PLANETS, t);
assert.equal(result.positions.length, 10);
assert.ok(result.positions.every(p => Number.isFinite(p.eclipticLongitudeDeg)));
assert.equal(result.epoch.deltaTSource, 'synthetic install check');
assert.equal(engine.calculateModernPlanetsUt1(PLANETS, t).positions.length, 10);
assert.equal(engine.calculateLunarPointsUt1(LUNAR_POINTS, t).positions.length, 4);
const star = engine.calculateStarUt1({epochTdb:2451545, rightAscensionDeg:90, declinationDeg:20,
  properMotionRaCosDecMasPerYear:10, properMotionDecMasPerYear:-20,
  parallaxMas:10, radialVelocityKmPerSecond:5}, true, t);
assert.ok(Number.isFinite(star.ecliptic.longitudeDeg));
if (process.env.CHIRON_SPK_PATH) {
  engine.loadChiron(process.env.CHIRON_SPK_PATH);
  assert.ok(Number.isFinite(engine.calculateChironUt1(t).ecliptic.longitudeDeg));
}
engine.close();
assert.throws(() => engine.calculateUt1(PLANETS, {}), e => e instanceof PlanetaryError && e.code === 'ENGINE_CLOSED');
console.log('npm-installed planetary and extended interfaces verified');
