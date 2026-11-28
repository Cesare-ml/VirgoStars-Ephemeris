// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): export caller-supplied local identities for testing.
// This fixture contains names and aliases from the input; it is not a license
// grant or a scientific validation and must not be distributed implicitly.
import { readFileSync, writeFileSync } from 'node:fs';

const [input, output, ...rest] = process.argv.slice(2);
if (!input || !output || rest.length) {
  throw new Error('Usage: node export_local_star_index_fixture.mjs <manifest.json> <new-fixture.tsv>');
}
const manifest = JSON.parse(readFileSync(input, 'utf8'));
if (manifest.schema !== 'virgostars-star-manifest/2' || !Array.isArray(manifest.stars)) {
  throw new Error('Expected a virgostars-star-manifest/2 with a stars array');
}
const field = (value) => {
  if (typeof value !== 'string' || value.length === 0 || /[\t\r\n]/.test(value)) {
    throw new Error('Invalid identity field');
  }
  return value;
};
const rows = manifest.stars.map((star) => {
  const identifier = Number.isSafeInteger(star.hip) && star.hip > 0 ? `HIP ${star.hip}` : star.sourceId;
  const rv = star.radialVelocityKmS;
  if (rv != null && (typeof rv !== 'number' || !Number.isFinite(rv))) {
    throw new Error('Invalid radial velocity');
  }
  if (!Array.isArray(star.aliases)) throw new Error('Expected an aliases array');
  return [field(star.name), field(identifier), rv == null ? '' : String(rv), ...star.aliases.map(field)].join('\t');
});
writeFileSync(output, rows.join('\n') + '\n', { encoding: 'utf8', flag: 'wx' });
console.log(`Wrote ${rows.length} identity records`);
