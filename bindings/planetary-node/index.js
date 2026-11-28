'use strict';
// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): narrowly scoped Node planetary v1 API.
// Modification (2026-11-28): select a bundled platform addon when available.
const path = require('node:path');
const { existsSync, readFileSync, statSync } = require('node:fs');

const PLANETS = Object.freeze(['Sun', 'Moon', 'Mercury', 'Venus', 'MarsBarycenter',
  'JupiterBarycenter', 'SaturnBarycenter', 'UranusBarycenter', 'NeptuneBarycenter', 'PlutoBarycenter']);
const LUNAR_POINTS = Object.freeze(['MeanNode', 'TrueNode', 'MeanApogee', 'OsculatingApogee']);
const STAR_FIELDS = ['epochTdb', 'rightAscensionDeg', 'declinationDeg', 'properMotionRaCosDecMasPerYear',
  'properMotionDecMasPerYear', 'parallaxMas', 'radialVelocityKmPerSecond'];

class PlanetaryError extends Error {
  constructor(code, message, target = null, cause) {
    super(message, cause === undefined ? undefined : { cause });
    this.name = 'PlanetaryError';
    this.code = code;
    this.target = target;
  }
}
let addon;
function checkTime(time) {
  if (time === null || typeof time !== 'object' || Array.isArray(time) ||
      typeof time.jdUt1 !== 'number' || typeof time.deltaTSeconds !== 'number' ||
      typeof time.uncertaintySeconds !== 'number') {
    throw new PlanetaryError('INVALID_TIME', 'UT1, ΔT and its uncertainty must be numbers.');
  }
  if (typeof time.source !== 'string') throw new PlanetaryError('INVALID_SOURCE', 'A ΔT source string is required.');
}
function checkedOutcome(outcome, key) {
  if (outcome.error) throw new PlanetaryError(outcome.error.code, outcome.error.message, outcome.error.target ?? null);
  if (!outcome[key]) throw new PlanetaryError('UNKNOWN', 'Native adapter returned no result.');
  return outcome[key];
}
function native() {
  if (addon) return addon;
  const bundled = path.join(__dirname, 'native', `${process.platform}-${process.arch}`, 'virgostars_planetary.node');
  let file = bundled;
  try { statSync(file); } catch (error) {
    if (error.code !== 'ENOENT' && error.code !== 'ENOTDIR') {
      throw new PlanetaryError('NATIVE_LOAD', 'Cannot inspect native addon.', null, error);
    }
    // Source checkouts built locally retain the original flat location.
    file = path.join(__dirname, 'native', 'virgostars_planetary.node');
  }
  try { statSync(file); } catch (error) {
    const missing = error.code === 'ENOENT' || error.code === 'ENOTDIR';
    const hint = existsSync(path.join(__dirname, 'native', 'sha256.json'))
      ? `No bundled addon for ${process.platform}-${process.arch}.`
      : 'Native addon missing; run npm run build.';
    throw new PlanetaryError(missing ? 'NATIVE_MISSING' : 'NATIVE_LOAD',
      missing ? hint : 'Cannot inspect native addon.', null, error);
  }
  try { addon = require(file); } catch (error) {
    throw new PlanetaryError('NATIVE_LOAD', 'Cannot load native addon.', null, error);
  }
  return addon;
}

class StarCatalog {
  #catalog;
  /** Load the bundled IAU name/HIP2 subset, including name-only records. */
  static builtin() {
    const packaged = path.join(__dirname, 'data', 'iau_hip2.json');
    const checkout = path.join(__dirname, '../planetary-python/python/virgostars_planetary/data/iau_hip2.json');
    let records;
    try { records = JSON.parse(readFileSync(existsSync(packaged) ? packaged : checkout, 'utf8')); }
    catch (error) { throw new PlanetaryError('INVALID_CATALOG', 'Cannot load bundled star catalog.', null, error); }
    return new StarCatalog(records.map(record => {
      const a = record.astrometry;
      return { ...record, astrometry: a == null ? null : {
        epochTdb: a.epoch_tdb, rightAscensionDeg: a.right_ascension_deg,
        declinationDeg: a.declination_deg, properMotionRaCosDecMasPerYear: a.proper_motion_ra_cos_dec_mas_per_year,
        properMotionDecMasPerYear: a.proper_motion_dec_mas_per_year, parallaxMas: a.parallax_mas,
        radialVelocityKmPerSecond: a.radial_velocity_km_per_second,
      }};
    }));
  }
  constructor(records) {
    if (!Array.isArray(records)) throw new PlanetaryError('INVALID_CATALOG', 'Records must be an array.');
    // napi's optional properties accept undefined, whereas JSON represents
    // explicitly missing data as null. Preserve either spelling for callers.
    const normalized = records.map(record => {
      if (!record || typeof record !== 'object' || Array.isArray(record)) return record;
      if (record.astrometry == null) return { ...record, astrometry: undefined };
      const a = record.astrometry;
      if (typeof a !== 'object' || Array.isArray(a)) return record;
      return { ...record, astrometry: { ...a, radialVelocityKmPerSecond: a.radialVelocityKmPerSecond ?? undefined } };
    });
    try { this.#catalog = new (native().NativeStarCatalog)(normalized); } catch (error) {
      if (error instanceof PlanetaryError) throw error;
      throw new PlanetaryError('INVALID_CATALOG', 'Cannot construct star catalog.', null, error);
    }
  }
  get length() { return this.#catalog.length; }
  candidates(name) {
    if (typeof name !== 'string') throw new PlanetaryError('INVALID_ARGUMENT', 'A name is required.');
    return this.#catalog.candidates(name);
  }
  lookup(name) {
    const candidates = this.candidates(name);
    if (candidates.length === 0) throw new PlanetaryError('STAR_NOT_FOUND', 'Star name not found.');
    if (candidates.length > 1) throw new PlanetaryError('STAR_AMBIGUOUS', 'Star name has multiple matches.');
    return candidates[0];
  }
  calculateUt1(engine, name, missingVelocity, solarDeflection, time) {
    if (!(engine instanceof PlanetaryEngine) || !['reject', 'assumeZero'].includes(missingVelocity)) {
      throw new PlanetaryError('INVALID_ARGUMENT', 'An engine and explicit radial-velocity policy are required.');
    }
    const record = this.lookup(name);
    if (!record.astrometry) throw new PlanetaryError('MISSING_ASTROMETRY', 'Star astrometry is unavailable.');
    const assumed = record.astrometry.radialVelocityKmPerSecond == null;
    if (assumed && missingVelocity === 'reject') throw new PlanetaryError('MISSING_RADIAL_VELOCITY', 'Radial velocity is unavailable.');
    const astrometry = { ...record.astrometry, radialVelocityKmPerSecond: assumed ? 0 : record.astrometry.radialVelocityKmPerSecond };
    return { name: record.name, identifier: record.identifier, provenance: record.provenance,
      radialVelocityAssumedZero: assumed, position: engine.calculateStarUt1(astrometry, solarDeflection, time) };
  }
}

class PlanetaryEngine {
  #engine;
  #closed = false;
  constructor(de441Path) {
    if (typeof de441Path !== 'string' || de441Path.length === 0) {
      throw new PlanetaryError('INVALID_ARGUMENT', 'A nonempty DE441 file path is required.');
    }
    const { NativePlanetary } = native();
    if (typeof NativePlanetary !== 'function') {
      throw new PlanetaryError('NATIVE_LOAD', 'Native addon does not provide the planetary v1 interface.');
    }
    try { this.#engine = new NativePlanetary(de441Path); } catch (error) {
      throw new PlanetaryError('EPHEMERIS_FILE', 'Cannot open the classic DE441 file.', null, error);
    }
  }
  close() {
    if (!this.#closed) {
      this.#engine.close();
      this.#closed = true;
    }
  }
  loadChiron(spkPath) {
    if (this.#closed) throw new PlanetaryError('ENGINE_CLOSED', 'Engine is closed.');
    if (typeof spkPath !== 'string' || !spkPath) throw new PlanetaryError('INVALID_ARGUMENT', 'A Chiron SPK path is required.');
    const error = this.#engine.loadChiron(spkPath);
    if (error) throw new PlanetaryError(error.code, error.message);
  }
  calculateLunarPointsUt1(targets, time) {
    if (this.#closed) throw new PlanetaryError('ENGINE_CLOSED', 'Engine is closed.');
    if (!Array.isArray(targets) || targets.length > LUNAR_POINTS.length ||
        !Array.from(targets).every(target => typeof target === 'string')) {
      throw new PlanetaryError('INVALID_TARGETS', 'Targets must be an array of lunar-point names.');
    }
    checkTime(time);
    return checkedOutcome(this.#engine.lunarPoints(targets, time), 'lunar');
  }
  calculateModernPlanetsUt1(targets, time) {
    if (this.#closed) throw new PlanetaryError('ENGINE_CLOSED', 'Engine is closed.');
    if (!Array.isArray(targets) || targets.length > PLANETS.length ||
        !Array.from(targets).every(target => typeof target === 'string')) {
      throw new PlanetaryError('INVALID_TARGETS', 'Targets must be an array of planet names.');
    }
    checkTime(time);
    return checkedOutcome(this.#engine.modernPlanets(targets, time), 'lunar');
  }
  calculateChironUt1(time) {
    if (this.#closed) throw new PlanetaryError('ENGINE_CLOSED', 'Engine is closed.');
    checkTime(time);
    return checkedOutcome(this.#engine.chiron(time), 'chiron');
  }
  calculateStarUt1(astrometry, solarDeflection, time) {
    if (this.#closed) throw new PlanetaryError('ENGINE_CLOSED', 'Engine is closed.');
    if (!astrometry || typeof astrometry !== 'object' || Array.isArray(astrometry) ||
        !STAR_FIELDS.every(field => typeof astrometry[field] === 'number') || typeof solarDeflection !== 'boolean') {
      throw new PlanetaryError('INVALID_ARGUMENT', 'Explicit stellar astrometry and solar-deflection choice are required.');
    }
    checkTime(time);
    return checkedOutcome(this.#engine.star(astrometry, solarDeflection, time), 'star');
  }
  calculateUt1(targets, time) {
    if (this.#closed) throw new PlanetaryError('ENGINE_CLOSED', 'Engine is closed.');
    if (!Array.isArray(targets) || targets.length > PLANETS.length ||
        !Array.from(targets).every(target => typeof target === 'string')) {
      throw new PlanetaryError('INVALID_TARGETS', 'Targets must be an array of target names.');
    }
    checkTime(time);
    const outcome = this.#engine.calculate(targets, time);
    if (outcome.error) {
      throw new PlanetaryError(outcome.error.code, outcome.error.message, outcome.error.target ?? null);
    }
    if (!outcome.result) throw new PlanetaryError('UNKNOWN', 'Native adapter returned no result.');
    return outcome.result;
  }
}
module.exports = { PLANETS, LUNAR_POINTS, PlanetaryEngine, PlanetaryError, StarCatalog };
