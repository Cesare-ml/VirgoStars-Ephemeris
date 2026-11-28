// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): package a caller's locally calculated records.
// Output retains third-party-derived values; local use is not a data license.
import { readFileSync, writeFileSync } from 'node:fs';

const [input, output, format, manifestPath, ...extra] = process.argv.slice(2);
if (!input || !output || !manifestPath || !['node', 'python'].includes(format) || extra.length) {
  throw new Error('Usage: node local_star_catalog_json.mjs <local-astrometry.tsv> <new-catalog.json> <node|python> <source-manifest.json>');
}
const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
if (manifest.schema !== 'virgostars-star-manifest/2' || !Array.isArray(manifest.stars)) throw new Error('Invalid source manifest');
const sources = new Map();
for (const star of manifest.stars) {
  const id = Number.isSafeInteger(star.hip) && star.hip > 0 ? `HIP ${star.hip}` : star.sourceId;
  const key = JSON.stringify([star.name, id]);
  if (!star.name || !id || sources.has(key)) throw new Error('Invalid or duplicate source identity');
  sources.set(key, star);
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
  const sourceKey = JSON.stringify(values.slice(0, 2));
  const source = sources.get(sourceKey);
  if (!source || !Array.isArray(source.aliases) || JSON.stringify(source.aliases) !== JSON.stringify(values.slice(9)) ||
      (source.radialVelocityKmS ?? '') !== (values[2] === '' ? '' : Number(values[2]))) {
    throw new Error('Astrometry record does not match source manifest');
  }
  sources.delete(sourceKey);
  if (source.lookupWarnings != null && !Array.isArray(source.lookupWarnings)) throw new Error('Invalid source warnings');
  if (source.externalDiagnosticWarnings != null && !Array.isArray(source.externalDiagnosticWarnings)) throw new Error('Invalid diagnostic warnings');
  const gaiaStatus = source.gaiaComparisonStatus ?? 'not_run';
  if (!['not_run', 'not_compared', 'within_threshold', 'above_threshold'].includes(gaiaStatus)) throw new Error('Invalid Gaia diagnostic status');
  const warnings = source.lookupWarnings?.length ?? 0;
  const externalWarnings = source.externalDiagnosticWarnings?.length ?? 0;
  const parts = values.slice(3, 9);
  if (parts.some(Boolean) && !parts.every(Boolean)) throw new Error('Incomplete astrometry record');
  const astrometry = parts.every(Boolean) ? Object.fromEntries(keys.map((key, index) => {
    const value = index === 6 ? values[2] : parts[index];
    const number = value === '' && index === 6 ? null : Number(value);
    if (number !== null && !Number.isFinite(number)) throw new Error('Invalid astrometry number');
    return [key, number];
  })) : null;
  return { name: values[0], identifier: values[1], aliases: values.slice(9),
    provenance: `project identities and radial velocity; HIP2 I/311 astrometry; ${quality} policy; ${warnings} source warning(s), ${externalWarnings} external diagnostic warning(s); Gaia: ${gaiaStatus}; see manifest`, astrometry };
});
if (sources.size !== 0) throw new Error('Astrometry data does not include every source record');
writeFileSync(output, JSON.stringify(records, null, 2) + '\n', { encoding: 'utf8', flag: 'wx' });
console.log(`Wrote ${records.length} local identities with ${records.filter(r => r.astrometry).length} astrometry entries`);
