// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): optional isolated backend shadow comparison.
// This test process does not change the backend or its provider.
'use strict';
const assert = require('node:assert/strict');
const path = require('node:path');
const { PLANETS, PlanetaryEngine } = require(process.env.PLANETARY_NODE_MODULE);
process.env.ASTRODIENST_EPHE_PATH = path.dirname(process.env.DE441_PATH);
const backend = require(process.env.BACKEND_ASTROLOGY_FUNC);
const names = ['Sun','Moon','Mercury','Venus','Mars','Jupiter','Saturn','Uranus','Neptune','Pluto'];
const chart = backend.getPianetiCase('2000-01-01 12:00:00', 12.5, 41.9,
  [0,1,2,3,4,5,6,7,8,9], false, false);
const engine = new PlanetaryEngine(process.env.DE441_PATH);
try {
  // For this synthetic test, interpret the backend's UTC calendar numerically
  // as UT1 and supply a fictional ΔT; this is not a civil-time conversion.
  const result = engine.calculateUt1(PLANETS, {jdUt1:2451545, deltaTSeconds:64,
    uncertaintySeconds:2, source:'synthetic shadow assumption'});
  let maxArcseconds = 0;
  for (let i = 0; i < names.length; i++) {
    const existing = chart.planets[names[i]];
    const candidate = result.positions[i];
    assert.ok(Number.isFinite(existing.longitude));
    assert.ok(Number.isFinite(existing.longitudeSpeed));
    assert.ok(Number.isFinite(candidate.eclipticLongitudeDeg));
    const diff = Math.abs(((existing.longitude - candidate.eclipticLongitudeDeg + 540) % 360) - 180);
    maxArcseconds = Math.max(maxArcseconds, diff * 3600);
  }
  process.stdout.write(JSON.stringify({count:names.length, maxArcseconds}));
} finally { engine.close(); }
