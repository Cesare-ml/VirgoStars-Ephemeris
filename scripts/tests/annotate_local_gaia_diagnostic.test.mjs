// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): test local Gaia diagnostic provenance handling.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, unlinkSync, writeFileSync, rmdirSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';

test('local diagnostics are hash-bound, non-destructive and explicitly uncertified', () => {
  const dir = mkdtempSync(join(tmpdir(), 'vse-gaia-audit-'));
  const manifest = join(dir, 'manifest.json'), diagnostic = join(dir, 'audit.csv'), output = join(dir, 'out.json');
  const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex');
  const run = (manifestHash = hash(manifest), diagnosticHash = hash(diagnostic), threshold = '0.1') =>
    spawnSync(process.execPath, ['scripts/annotate_local_gaia_diagnostic.mjs', manifest, manifestHash,
      diagnostic, diagnosticHash, threshold, output], {encoding: 'utf8'});
  try {
    writeFileSync(manifest, JSON.stringify({schema: 'virgostars-star-manifest/2', stars: [
      {name: 'Alpha', hip: 1, aliases: []}, {name: 'Beta', hip: 2, aliases: []}]}));
    writeFileSync(diagnostic, 'hip,separation_arcsec,assumed_zero_rv,neighbours,ruwe\n1,0.05,true,1,1.1\n2,0.2,false,1,\n');
    assert.notEqual(run('0'.repeat(64)).status, 0);
    assert.notEqual(run(hash(manifest), hash(diagnostic), '0x10').status, 0);
    assert.equal(run().status, 0);
    const annotated = JSON.parse(readFileSync(output, 'utf8'));
    assert.equal(annotated.gaiaDiagnostic.compared, 2);
    assert.equal(annotated.gaiaDiagnostic.flagged, 1);
    assert.match(annotated.gaiaDiagnostic.kind, /NOT_CERTIFICATION/);
    assert.equal(annotated.stars[0].externalDiagnosticWarnings, undefined);
    assert.equal(annotated.stars[0].gaiaComparisonStatus, 'within_threshold');
    assert.equal(annotated.stars[1].gaiaComparisonStatus, 'above_threshold');
    assert.equal(annotated.stars[1].externalDiagnosticWarnings[0].separationArcsec, 0.2);
    assert.notEqual(run().status, 0);
  } finally {
    for (const path of [manifest, diagnostic, output]) { try { unlinkSync(path); } catch {} }
    rmdirSync(dir);
  }
});
