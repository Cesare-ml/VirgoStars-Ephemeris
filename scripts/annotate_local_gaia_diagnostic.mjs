// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): retain observational diagnostics in local manifests.
// Inputs and output may contain separately licensed data; this tool does not
// fetch, publish, authenticate sources, approve identities or certify accuracy.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';

const [manifestPath, manifestSha, diagnosticPath, diagnosticSha, thresholdText, outputPath, ...extra] = process.argv.slice(2);
if (!manifestPath || !diagnosticPath || !outputPath || extra.length ||
    !/^[0-9a-f]{64}$/.test(manifestSha || '') || !/^[0-9a-f]{64}$/.test(diagnosticSha || '')) {
  throw new Error('Usage: node annotate_local_gaia_diagnostic.mjs <manifest.json> <manifest-sha256> <diagnostic.csv> <diagnostic-sha256> <threshold-arcsec> <new-manifest.json>');
}
const decimal = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const threshold = Number(thresholdText);
if (!decimal.test(thresholdText || '') || !Number.isFinite(threshold) || threshold <= 0) throw new Error('A positive finite diagnostic threshold is required');
function pinned(path, expected) {
  const bytes = readFileSync(path);
  if (createHash('sha256').update(bytes).digest('hex') !== expected) throw new Error('Input SHA-256 mismatch');
  return bytes.toString('utf8').replace(/^\uFEFF/, '');
}
const manifest = JSON.parse(pinned(manifestPath, manifestSha));
if (manifest.schema !== 'virgostars-star-manifest/2' || !Array.isArray(manifest.stars) || manifest.gaiaDiagnostic) {
  throw new Error('Expected an unannotated virgostars-star-manifest/2');
}
const byHip = new Map();
for (const star of manifest.stars) {
  if (star.externalDiagnosticWarnings != null || star.gaiaComparisonStatus != null) throw new Error('Input already contains external diagnostic annotations');
  star.gaiaComparisonStatus = 'not_compared';
  if (star.hip == null) continue;
  if (!Number.isSafeInteger(star.hip) || star.hip <= 0 || byHip.has(star.hip)) throw new Error('Invalid or duplicate HIP in manifest');
  byHip.set(star.hip, star);
}
const lines = pinned(diagnosticPath, diagnosticSha).replace(/\r\n/g, '\n').split('\n');
if (lines.at(-1) === '') lines.pop();
if (lines.shift() !== 'hip,separation_arcsec,assumed_zero_rv,neighbours,ruwe') throw new Error('Unexpected diagnostic CSV header');
const seen = new Set();
let flagged = 0;
for (const line of lines) {
  const row = line.split(',');
  if (row.length !== 5 || !/^[1-9]\d*$/.test(row[0]) || !['true', 'false'].includes(row[2]) || !/^[1-9]\d*$/.test(row[3])) {
    throw new Error('Malformed diagnostic row');
  }
  const hip = Number(row[0]), separation = Number(row[1]), neighbours = Number(row[3]);
  const ruwe = row[4] === '' ? null : Number(row[4]);
  if (!Number.isSafeInteger(hip) || !Number.isSafeInteger(neighbours) || !decimal.test(row[1]) || !Number.isFinite(separation) || separation < 0 ||
      (ruwe !== null && (!decimal.test(row[4]) || !Number.isFinite(ruwe) || ruwe <= 0)) || seen.has(hip) || !byHip.has(hip)) {
    throw new Error('Invalid, duplicate or unknown diagnostic identity');
  }
  seen.add(hip);
  byHip.get(hip).gaiaComparisonStatus = separation > threshold ? 'above_threshold' : 'within_threshold';
  if (separation > threshold) {
    const star = byHip.get(hip);
    star.externalDiagnosticWarnings = [{ code: 'GAIA_J2016_DIAGNOSTIC_DISCREPANCY',
      detail: 'Observed positional separation exceeds a diagnostic threshold; it does not establish error, identity or accuracy.',
      separationArcsec: separation, thresholdArcsec: threshold, assumedZeroRadialVelocity: row[2] === 'true',
      gaiaNeighbours: neighbours, gaiaRuwe: ruwe }];
    flagged++;
  }
}
if (seen.size === 0) throw new Error('Diagnostic contains no comparisons');
manifest.gaiaDiagnostic = { kind: 'OBSERVATIONAL_DIAGNOSTIC_NOT_CERTIFICATION',
  sourceManifestSha256: manifestSha, diagnosticSha256: diagnosticSha, thresholdArcsec: threshold,
  compared: seen.size, flagged, epoch: 'J2016.0 TCB approximated as equal numeric TDB JD',
  source: 'Gaia DR3 hipparcos2_best_neighbour and gaia_source; inspect original observations and rights separately' };
writeFileSync(outputPath, JSON.stringify(manifest, null, 2) + '\n', { encoding: 'utf8', flag: 'wx' });
console.log(JSON.stringify({ compared: seen.size, flagged }));
