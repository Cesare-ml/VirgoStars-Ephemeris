'use strict';
// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): narrowly scoped Node planetary v1 API.
// Modification (2026-11-28): select a bundled platform addon when available.
const path = require('node:path');
const { existsSync, statSync } = require('node:fs');

const PLANETS = Object.freeze(['Sun', 'Moon', 'Mercury', 'Venus', 'MarsBarycenter',
  'JupiterBarycenter', 'SaturnBarycenter', 'UranusBarycenter', 'NeptuneBarycenter', 'PlutoBarycenter']);

class PlanetaryError extends Error {
  constructor(code, message, target = null, cause) {
    super(message, cause === undefined ? undefined : { cause });
    this.name = 'PlanetaryError';
    this.code = code;
    this.target = target;
  }
}
let addon;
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
  calculateUt1(targets, time) {
    if (this.#closed) throw new PlanetaryError('ENGINE_CLOSED', 'Engine is closed.');
    if (!Array.isArray(targets) || targets.length > PLANETS.length ||
        !Array.from(targets).every(target => typeof target === 'string')) {
      throw new PlanetaryError('INVALID_TARGETS', 'Targets must be an array of target names.');
    }
    if (time === null || typeof time !== 'object' || Array.isArray(time) ||
        typeof time.jdUt1 !== 'number' || typeof time.deltaTSeconds !== 'number' ||
        typeof time.uncertaintySeconds !== 'number') {
      throw new PlanetaryError('INVALID_TIME', 'UT1, ΔT and its uncertainty must be numbers.');
    }
    if (typeof time.source !== 'string') {
      throw new PlanetaryError('INVALID_SOURCE', 'A ΔT source string is required.');
    }
    const outcome = this.#engine.calculate(targets, time);
    if (outcome.error) {
      throw new PlanetaryError(outcome.error.code, outcome.error.message, outcome.error.target ?? null);
    }
    if (!outcome.result) throw new PlanetaryError('UNKNOWN', 'Native adapter returned no result.');
    return outcome.result;
  }
}
module.exports = { PLANETS, PlanetaryEngine, PlanetaryError };
