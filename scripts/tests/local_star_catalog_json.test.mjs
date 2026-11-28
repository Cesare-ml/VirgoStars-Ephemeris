// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): verify local catalog format conversion.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, unlinkSync, writeFileSync, rmdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

test('local converter preserves nulls, aliases and the chosen quality policy', () => {
  const dir = mkdtempSync(join(tmpdir(), 'vse-local-star-'));
  const input = join(dir, 'fixture.tsv');
  const manifest = join(dir, 'manifest.json');
  const nodeFile = join(dir, 'node.json');
  const pythonFile = join(dir, 'python.json');
  const mismatchFile = join(dir, 'mismatch.json');
  try {
    writeFileSync(input, 'quality\tstrict\nAlpha\tHIP 1\t\t2451545\t90\t20\t10\t-20\t10\tA\nBeta\tHIP 2\t\t\t\t\t\t\t\n');
    writeFileSync(manifest, JSON.stringify({schema: 'virgostars-star-manifest/2', stars: [
      {name: 'Alpha', hip: 1, aliases: ['A'], radialVelocityKmS: null, lookupWarnings: [{code: 'REVIEW'}], externalDiagnosticWarnings: [{code: 'GAIA'}]},
      {name: 'Beta', hip: 2, aliases: [], radialVelocityKmS: null},
    ]}));
    const convert = (destination, format) => spawnSync(process.execPath,
      ['scripts/local_star_catalog_json.mjs', input, destination, format, manifest], { encoding: 'utf8' });
    assert.equal(convert(nodeFile, 'node').status, 0);
    assert.equal(convert(pythonFile, 'python').status, 0);
    const a = JSON.parse(readFileSync(nodeFile, 'utf8'));
    const b = JSON.parse(readFileSync(pythonFile, 'utf8'));
    assert.equal(a.length, 2);
    assert.deepEqual(a[0].aliases, ['A']);
    assert.equal(a[0].astrometry.radialVelocityKmPerSecond, null);
    assert.equal(b[0].astrometry.radial_velocity_km_per_second, null);
    assert.equal(a[1].astrometry, null);
    assert.match(a[0].provenance, /strict policy/);
    assert.match(a[0].provenance, /1 source warning\(s\), 1 external diagnostic warning/);
    assert.match(a[1].provenance, /0 source warning\(s\), 0 external diagnostic warning/);
    assert.notEqual(convert(nodeFile, 'node').status, 0);
    writeFileSync(input, 'quality\tstrict\nAlpha\tHIP 1\t\t2451545\t90\t20\t10\t-20\t10\twrong-alias\n');
    assert.notEqual(convert(mismatchFile, 'node').status, 0);
  } finally {
    for (const path of [input, manifest, nodeFile, pythonFile, mismatchFile]) { try { unlinkSync(path); } catch {} }
    rmdirSync(dir);
  }
});
