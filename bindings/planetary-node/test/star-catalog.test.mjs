// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): test the explicit stellar identity adapter.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { mkdtempSync, writeFileSync, unlinkSync, rmdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
const require = createRequire(import.meta.url);
const { StarCatalog, PlanetaryEngine, PlanetaryError } = require('../index.js');
const synthetic = require('./synthetic.cjs');
const a = { epochTdb: 2451545, rightAscensionDeg: 90, declinationDeg: 20,
  properMotionRaCosDecMasPerYear: 10, properMotionDecMasPerYear: -20, parallaxMas: 10,
  radialVelocityKmPerSecond: null };
const records = [
  { name: 'Fictional', identifier: 'FIC 1', aliases: ['shared'], provenance: 'synthetic', astrometry: a },
  { name: 'Other', identifier: 'FIC 2', aliases: ['shared'], provenance: 'synthetic', astrometry: null },
];
const fail = code => e => e instanceof PlanetaryError && e.code === code;
test('catalog searches identifiers and preserves ambiguous names', () => {
  const c = new StarCatalog(records);
  assert.equal(c.length, 2);
  assert.equal(c.lookup(' fic 1 ').name, 'Fictional');
  assert.equal(c.candidates('SHARED').length, 2);
  assert.throws(() => c.lookup('shared'), fail('STAR_AMBIGUOUS'));
  assert.throws(() => c.lookup('unknown'), fail('STAR_NOT_FOUND'));
  assert.throws(() => new StarCatalog([...records, records[0]]), fail('INVALID_CATALOG'));
});
test('catalog calculations require an explicit missing-radial-velocity choice', () => {
  const dir = mkdtempSync(join(tmpdir(), 'vse-catalog-'));
  const file = join(dir, 'fictional.eph');
  writeFileSync(file, synthetic());
  const engine = new PlanetaryEngine(file);
  const catalog = new StarCatalog(records);
  const time = { jdUt1: 2461355, deltaTSeconds: 64, uncertaintySeconds: 2, source: 'test' };
  try {
    assert.throws(() => catalog.calculateUt1(engine, 'Other', 'reject', false, time), fail('MISSING_ASTROMETRY'));
    assert.throws(() => catalog.calculateUt1(engine, 'Fictional', 'reject', false, time), fail('MISSING_RADIAL_VELOCITY'));
    const r = catalog.calculateUt1(engine, 'Fictional', 'assumeZero', false, time);
    assert.equal(r.radialVelocityAssumedZero, true);
    assert.ok(Number.isFinite(r.position.ecliptic.longitudeDeg));
  } finally { engine.close(); unlinkSync(file); rmdirSync(dir); }
});
