// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): package a caller's locally calculated records.
// Output retains third-party-derived values; local use is not a data license.
import { readFileSync, writeFileSync } from 'node:fs';

const [input, output, format, ...extra] = process.argv.slice(2);
if (!input || !output || !['node', 'python'].includes(format) || extra.length) {
  throw new Error('Usage: node local_star_catalog_json.mjs <local-astrometry.tsv> <new-catalog.json> <node|python>');
}
const lines = readFileSync(input, 'utf8').replace(/\r\n/g, '\n').split('\n');
if (lines.at(-1) === '') lines.pop();
const [header, quality] = lines.shift().split('\t');
if (header !== 'quality' || !['strict', 'traditional', 'experimental'].includes(quality)) {
  throw new Error('Invalid quality header');
}
const keys = format === 'node'
  ? ['epochTdb', 'rightAscensionDeg', 'declinationDeg', 'properMotionRaCosDecMasPerYear', 'properMotionDecMasPerYear', 'parallaxMas', 'radialVelocityKmPerSecond']
  : ['epoch_tdb', 'right_ascension_deg', 'declination_deg', 'proper_motion_ra_cos_dec_mas_per_year', 'proper_motion_dec_mas_per_year', 'parallax_mas', 'radial_velocity_km_per_second'];
const records = lines.map(line => {
  const values = line.split('\t');
  if (values.length < 9 || !values[0] || !values[1]) throw new Error('Invalid astrometry record');
  const parts = values.slice(3, 9);
  if (parts.some(Boolean) && !parts.every(Boolean)) throw new Error('Incomplete astrometry record');
  const astrometry = parts.every(Boolean) ? Object.fromEntries(keys.map((key, index) => {
    const value = index === 6 ? values[2] : parts[index];
    const number = value === '' && index === 6 ? null : Number(value);
    if (number !== null && !Number.isFinite(number)) throw new Error('Invalid astrometry number');
    return [key, number];
  })) : null;
  return { name: values[0], identifier: values[1], aliases: values.slice(9),
    provenance: `project identities and radial velocity; HIP2 I/311 astrometry; ${quality} policy; source-manifest warnings not included`, astrometry };
});
writeFileSync(output, JSON.stringify(records, null, 2) + '\n', { encoding: 'utf8', flag: 'wx' });
console.log(`Wrote ${records.length} local identities with ${records.filter(r => r.astrometry).length} astrometry entries`);
