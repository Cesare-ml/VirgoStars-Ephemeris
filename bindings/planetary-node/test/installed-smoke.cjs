// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): exercise an npm-installed package in a fresh consumer.
'use strict';
const assert = require('node:assert/strict');
const { PlanetaryEngine, PlanetaryError, PLANETS } = require('virgostars-planetary-node');
const engine = new PlanetaryEngine(process.env.DE441_PATH);
const result = engine.calculateUt1(PLANETS, {jdUt1:2451545, deltaTSeconds:64,
  uncertaintySeconds:2, source:'synthetic install check'});
assert.equal(result.positions.length, 10);
assert.ok(result.positions.every(p => Number.isFinite(p.eclipticLongitudeDeg)));
assert.equal(result.epoch.deltaTSource, 'synthetic install check');
engine.close();
assert.throws(() => engine.calculateUt1(PLANETS, {}), e => e instanceof PlanetaryError && e.code === 'ENGINE_CLOSED');
console.log('npm-installed planetary package: ten bodies and close verified');
