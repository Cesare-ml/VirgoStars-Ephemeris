'use strict';
// VirgoStars-Ephemeris Node binding: loader, constants and a Swiss-shaped facade.
// Experimental. No astronomy is computed here; see src/lib.rs and the Rust core.
// Licensed CPAL-1.0 (see LICENSE); "Powered by VirgoStars" attribution applies.
// Modification (2026-11-18): expose opt-in analytic deflection diagnostic.
// Modification (2026-11-18): expose explicit historical Delta T scenarios.
// Modification (2026-11-18): expose opt-in long-term house-angle provider.
// Modification (2026-11-28): distinguish absent native addon from load failure.

const path = require('node:path');
const { statSync } = require('node:fs');
const { prepareStarCatalog, auditStarCatalogCoverage, validateLookupWarnings, validateExplicitAstrometry, validateMagnitudeInfo } = require('./star-catalog.js');
const { createHouseDiagnosticSession } = require('./house-diagnostics.js');

let native;
function loadNative() {
  if (!native) {
    const addonPath = path.join(__dirname, 'native', 'virgostars_ephemeris.node');
    try {
      statSync(addonPath);
    } catch (error) {
      const missing = error.code === 'ENOENT' || error.code === 'ENOTDIR';
      const code = missing ? 'E_NATIVE_MISSING' : 'E_NATIVE_LOAD';
      const hint = missing ? 'build the addon first (npm run build)' : 'could not locate the native addon';
      const wrapped = new Error(`${code}: ${hint}: ${error.message}`, { cause: error });
      wrapped.code = code;
      throw wrapped;
    }
    try {
      native = require(addonPath);
    } catch (error) {
      const wrapped = new Error(`E_NATIVE_LOAD: could not load the native addon: ${error.message}`, { cause: error });
      wrapped.code = 'E_NATIVE_LOAD';
      throw wrapped;
    }
  }
  return native;
}

// Public Swiss-style constant values (the C API's documented numbers).
const constants = Object.freeze({
  SE_SUN: 0, SE_MOON: 1, SE_MERCURY: 2, SE_VENUS: 3, SE_MARS: 4,
  SE_JUPITER: 5, SE_SATURN: 6, SE_URANUS: 7, SE_NEPTUNE: 8, SE_PLUTO: 9,
  SE_MEAN_NODE: 10, SE_TRUE_NODE: 11, SE_MEAN_APOG: 12, SE_OSCU_APOG: 13, SE_CHIRON: 15,
  SE_PLUTO_PICKERING: 54,
  SE_GREG_CAL: 1, SE_JUL_CAL: 0,
  SE_EARTH: 14,
  SEFLG_JPLEPH: 1, SEFLG_SWIEPH: 2, SEFLG_MOSEPH: 4, SEFLG_HELCTR: 8, SEFLG_SPEED: 256,
  SEFLG_NOGDEFL: 512, SEFLG_NOABERR: 1024, SEFLG_EQUATORIAL: 2048,
  SE_ASC: 0, SE_MC: 1, SE_ARMC: 2, SE_VERTEX: 3, SE_EQUASC: 4, SE_COASC1: 5, SE_COASC2: 6, SE_POLASC: 7,
  SE_ECL_CENTRAL: 1, SE_ECL_NONCENTRAL: 2, SE_ECL_TOTAL: 4, SE_ECL_ANNULAR: 8, SE_ECL_PARTIAL: 16,
  SE_ECL_ANNULAR_TOTAL: 32, SE_ECL_PENUMBRAL: 64, SE_ECL_ALLTYPES_SOLAR: 63, SE_ECL_ALLTYPES_LUNAR: 84,
  SE_ECL2HOR: 0, SE_EQU2HOR: 1, SE_HOR2ECL: 0, SE_HOR2EQU: 1,
  SE_TRUE_TO_APP: 0, SE_APP_TO_TRUE: 1,
  SE_CALC_RISE: 1, SE_CALC_SET: 2, SE_CALC_MTRANSIT: 4, SE_CALC_ITRANSIT: 8,
  SE_BIT_DISC_CENTER: 256, SE_BIT_NO_REFRACTION: 512, SE_BIT_CIVIL_TWILIGHT: 1024,
  SE_BIT_NAUTIC_TWILIGHT: 2048, SE_BIT_ASTRO_TWILIGHT: 4096, SE_BIT_DISC_BOTTOM: 8192,
  SE_BIT_FIXED_DISC_SIZE: 16384, SE_BIT_FORCE_SLOW_METHOD: 32768,
});

const BODY_NAMES = ['Sun', 'Moon', 'Mercury', 'Venus', 'Mars', 'Jupiter', 'Saturn', 'Uranus', 'Neptune', 'Pluto'];
BODY_NAMES[10] = 'mean Node';
BODY_NAMES[11] = 'true Node';
BODY_NAMES[12] = 'mean Apogee';
BODY_NAMES[13] = 'osc. Apogee';
BODY_NAMES[14] = 'Earth';
BODY_NAMES[15] = 'Chiron';

function parseError(error) {
  const text = String(error && error.message ? error.message : error);
  const match = /^(E_[A-Z_]+): ?(.*)$/s.exec(text);
  return match ? { code: match[1], message: match[2] } : { code: 'E_UNKNOWN', message: text };
}

/**
 * One open DE441 file. Engines share no mutable state with each other.
 * Methods are synchronous and throw Errors whose `code` is a stable E_* string.
 */
class Engine {
  constructor(de441Path) {
    if (typeof de441Path !== 'string' || de441Path.length === 0) {
      const e = new Error('E_RANGE: a DE441 file path is required');
      e.code = 'E_RANGE';
      throw e;
    }
    try {
      this._native = new (loadNative().Engine)(de441Path);
    } catch (error) {
      throw Engine._wrap(error);
    }
  }

  static _wrap(error) {
    const { code, message } = parseError(error);
    const wrapped = new Error(`${code}: ${message}`);
    wrapped.code = code;
    return wrapped;
  }

  _call(fn) {
    try {
      return fn();
    } catch (error) {
      throw Engine._wrap(error);
    }
  }

  /** TDB Julian date input. Returns `{ xx, rflag, timeSource, notes }`. */
  calcTdb(jdTdb, ipl, flags = 0) {
    const r = this._call(() => this._native.calcTdb(jdTdb, ipl, flags));
    return { xx: r.xx, rflag: r.rflag, timeSource: r.timeSource, notes: r.notes };
  }

  /** Geometric Earth-centered ICRF state, TDB input, km and km/TDB day. */
  geometricStateTdb(jdTdb, ipl) {
    return this._call(() => this._native.geometricStateTdb(jdTdb, ipl));
  }

  /** Experimental corrected Earth-centered ICRF vector, TDB input. */
  experimentalApparentIcrfTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalApparentIcrfTdb(jdTdb, ipl));
  }

  /** Opt-in ICRF experiment with analytic solar-deflection velocity. */
  experimentalAnalyticDeflectionIcrfTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalAnalyticDeflectionIcrfTdb(jdTdb, ipl));
  }

  /** Experimental corrected direction, mean ecliptic of date; nutation omitted. */
  experimentalLongTermMeanEclipticTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalLongTermMeanEclipticTdb(jdTdb, ipl));
  }

  /** Experimental apparent direction; nutation is extrapolated, accuracy not established. */
  experimentalLongTermApparentTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalLongTermApparentTdb(jdTdb, ipl));
  }

  /** Experimental mixed frame with direct fitted obliquity; no accuracy guarantee. */
  experimentalLongTermDirectObliquityTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalLongTermDirectObliquityTdb(jdTdb, ipl));
  }

  /** Experimental numerical longitude-rate hypothesis, separate from base derivatives. */
  experimentalLongitudeRateCandidateTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalLongitudeRateCandidateTdb(jdTdb, ipl));
  }

  /** Diagnostic radial-rate candidate; base fields and angular speeds are unchanged. */
  experimentalRadialRateCandidateTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalRadialRateCandidateTdb(jdTdb, ipl));
  }

  /** Both experimental candidates; base.xx retains the original derivatives. */
  experimentalCombinedRateCandidateTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalCombinedRateCandidateTdb(jdTdb, ipl));
  }

  /** Latitude-rate diagnostic; does not modify the original derivatives. */
  experimentalLatitudeRateCandidateTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalLatitudeRateCandidateTdb(jdTdb, ipl));
  }

  /** Three diagnostic rates, separate from the original position derivatives. */
  experimentalThreeRateCandidateTdb(jdTdb, ipl) {
    return this._call(() => this._native.experimentalThreeRateCandidateTdb(jdTdb, ipl));
  }

  /** UT1 and explicit caller-provided Delta T; no UTC/civil-time inference. */
  experimentalThreeRateCandidateUt1(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source) {
    return this._call(() => {
      if (![jdUt1, deltaTSeconds, uncertaintySeconds].every(Number.isFinite) || typeof source !== 'string') {
        throw new Error('E_RANGE: UT1, Delta T, uncertainty and source are required');
      }
      if (!Number.isInteger(ipl)) throw new Error('E_UNSUPPORTED_BODY: target must be an integer from 0 to 9');
      return this._native.experimentalThreeRateCandidateUt1(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source);
    });
  }

  /** Explicit caller Delta T: UT1 input is not UTC or local civil time. */
  experimentalLongTermApparentUt1(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source) {
    return this._call(() => this._native.experimentalLongTermApparentUt1(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source));
  }

  /** Explicit UT1, caller Delta T, and the experimental mixed obliquity frame. */
  experimentalLongTermDirectObliquityUt1(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source) {
    return this._call(() => this._native.experimentalLongTermDirectObliquityUt1(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source));
  }

  /** Three fixed-UT1 Delta T samples; not a confidence or position interval. */
  experimentalLongTermApparentUt1Scenarios(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source) {
    return this._call(() => this._native.experimentalLongTermApparentUt1Scenarios(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source));
  }

  /** The same explicit samples using the experimental mixed frame. */
  experimentalLongTermDirectObliquityUt1Scenarios(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source) {
    return this._call(() => this._native.experimentalLongTermDirectObliquityUt1Scenarios(jdUt1, ipl, deltaTSeconds, uncertaintySeconds, source));
  }

  /** UT Julian date input, converted under the declared time policy. */
  calcUt(jdUt, ipl, flags = 0) {
    const r = this._call(() => this._native.calcUt(jdUt, ipl, flags));
    return { xx: r.xx, rflag: r.rflag, timeSource: r.timeSource, notes: r.notes };
  }

  /**
   * Load measured/predicted DeltaT from caller-supplied USNO files (deltat.data,
   * historic_deltat.data, optionally deltat.preds). Afterwards `calcUt` uses it and
   * `timeSource` reads DELTA_T_TABLE:MEASURED|PREDICTED:<seconds>:<1-sigma>.
   */
  loadDeltaT(deltatDataPath, historicDeltatPath, deltatPredsPath = null) {
    return this._call(() => this._native.loadDeltaT(deltatDataPath, historicDeltatPath, deltatPredsPath));
  }

  /**
   * Load a JPL small-body SPK (type 21, Sun-centered) for 2060 Chiron from a caller
   * supplied file; afterwards body 15 (SE_CHIRON) is available like the planets.
   */
  loadChiron(spkPath) {
    return this._call(() => this._native.loadChiron(spkPath));
  }

  /**
   * House astronomy (ARMC, true obliquity, Ascendant, Midheaven, Vertex, East Point and
   * the co-ascendants) from a UT Julian date; TT follows this engine's time policy,
   * including a loaded measured DeltaT table.
   */
  houseAnglesUt(jdUt, latitudeDeg, longitudeDegEast) {
    return this._call(() => this._native.houseAnglesUt(jdUt, latitudeDeg, longitudeDegEast));
  }

  /**
   * Horizon coordinates of an ecliptic (`equatorialInput` false) or equatorial-of-date
   * direction. Azimuth is measured from the SOUTH toward the west. Pressure 0 is
   * estimated from `geoaltM`.
   */
  azaltUt(jdUt, equatorialInput, lonDegEast, latDeg, geoaltM, pressureHpa, temperatureC, x0, x1) {
    const r = this._call(() => this._native.azaltUt(
      jdUt, Boolean(equatorialInput), lonDegEast, latDeg, geoaltM, pressureHpa, temperatureC, x0, x1));
    return {
      azimuthSouthDeg: r.azimuthSouthDeg, trueAltitudeDeg: r.trueAltitudeDeg,
      apparentAltitudeDeg: r.apparentAltitudeDeg, timeSource: r.timeSource,
    };
  }

  /** Inverse of `azaltUt` for a TRUE altitude: ecliptic lon/lat or RA/Dec of date. */
  azaltRevUt(jdUt, equatorialOutput, lonDegEast, latDeg, azimuthSouthDeg, trueAltitudeDeg) {
    const r = this._call(() => this._native.azaltRevUt(
      jdUt, Boolean(equatorialOutput), lonDegEast, latDeg, azimuthSouthDeg, trueAltitudeDeg));
    return { x0Deg: r.x0Deg, x1Deg: r.x1Deg, timeSource: r.timeSource };
  }

  /**
   * First rise/set/transit after `jdUt` for bodies 0..9 and Chiron (when loaded).
   * `rsmi` carries the Swiss event and option bits. Returns the UT Julian date, or
   * `null` when there is no event within `searchDays` days (default 2; at most 31).
   */
  riseTransUt(jdUt, ipl, rsmi, lonDegEast, latDeg, geoaltM, pressureHpa, temperatureC, searchDays = 2) {
    const r = this._call(() => this._native.riseTransUt(
      jdUt, ipl, rsmi, lonDegEast, latDeg, geoaltM, pressureHpa, temperatureC, searchDays));
    return r === undefined ? null : r;
  }

  /**
   * First lunar eclipse (penumbral included) with its maximum after `jdUt`. Times are UT
   * Julian dates; `kind` is the Swiss bit (4 total, 16 partial, 64 penumbral). The Earth's
   * shadow is enlarged by 1 % for the atmosphere, as the reference does. `backward` searches the
   * previous eclipse.
   */
  lunarEclipseUt(jdUt, backward = false) {
    return this._call(() => this._native.lunarEclipseUt(jdUt, Boolean(backward)));
  }

  /**
   * First solar eclipse with its greatest eclipse after `jdUt`: kind bits (4 total, 8 annular,
   * 16 partial, 32 hybrid, +1 central or +2 non-central), greatest eclipse and the instants the
   * penumbra, umbra and axis first and last touch the globe. UT Julian dates; WGS84 globe.
   */
  solarEclipseUt(jdUt, backward = false) {
    return this._call(() => this._native.solarEclipseUt(jdUt, Boolean(backward)));
  }

  /** Lunar-eclipse shadow magnitudes at a UT instant and the Moon's height from a place. */
  lunarHowUt(jdUt, lonDegEast, latDeg, heightM) {
    return this._call(() => this._native.lunarHowUt(jdUt, lonDegEast, latDeg, heightM));
  }

  /** Topocentric solar-eclipse circumstances at a place and a UT instant (see solar_local). */
  solarHowUt(jdUt, lonDegEast, latDeg, heightM) {
    return this._call(() => this._native.solarHowUt(jdUt, lonDegEast, latDeg, heightM));
  }

  /** The point of the globe under the shadow axis at a UT instant, with the circumstances there. */
  solarWhereUt(jdUt) {
    return this._call(() => this._native.solarWhereUt(jdUt));
  }

  /** Next (or previous) solar eclipse seen from a place, with local contacts (see solar_local). */
  solarWhenLocUt(jdUt, lonDegEast, latDeg, heightM, backward = false) {
    return this._call(() => this._native.solarWhenLocUt(jdUt, lonDegEast, latDeg, heightM, Boolean(backward)));
  }

  /** Explicit policy: 'strict' | 'traditional' | 'experimental'. */
  loadHipparcos(hip2Path, hips, policy) {
    return this._call(() => this._native.loadHipparcos(hip2Path, hips, policy));
  }

  /** `rvKmS = null` is an explicit assumption of 0 km/s, reported in `notes`. */
  fixstarTdb(hip, rvKmS, jdTdb, flags = 0) {
    const r = this._call(() => this._native.fixstarTdb(hip, rvKmS, jdTdb, flags));
    return { xx: r.xx, rflag: r.rflag, timeSource: r.timeSource, notes: r.notes };
  }

  /** Uses the same UT conversion and Delta T policy as calcUt. */
  fixstarUt(hip, rvKmS, jdUt, flags = 0) {
    const r = this._call(() => this._native.fixstarUt(hip, rvKmS, jdUt, flags));
    return { xx: r.xx, rflag: r.rflag, timeSource: r.timeSource, notes: r.notes };
  }

  /** Experimental caller-supplied ICRS astrometry; explicit TDB epoch. */
  fixstarExplicitTdb(astrometry, rvKmS, jdTdb, flags = 0) {
    return this._call(() => this._native.fixstarExplicitTdb(validateExplicitAstrometry(astrometry), rvKmS, jdTdb, flags));
  }

  /** Same explicit astrometry at UT using the engine's time policy. */
  fixstarExplicitUt(astrometry, rvKmS, jdUt, flags = 0) {
    return this._call(() => this._native.fixstarExplicitUt(validateExplicitAstrometry(astrometry), rvKmS, jdUt, flags));
  }
}

function julday(year, month, day, hour, gregorian = true) {
  try {
    return loadNative().julday(year, month, day, hour, Boolean(gregorian));
  } catch (error) {
    throw Engine._wrap(error);
  }
}

/** Explicit historical 2006 estimate; does not calculate its uncertainty. */
function experimentalEspenakMeeus2006DeltaT(decimalYear) {
  try { return loadNative().experimentalEspenakMeeus2006DeltaT(decimalYear); }
  catch (error) { throw Engine._wrap(error); }
}

function revjul(jd, gregorian = true) {
  try {
    return loadNative().revjul(jd, Boolean(gregorian));
  } catch (error) {
    throw Engine._wrap(error);
  }
}

/** Diagnostic filtering only: passing a policy is not scientific approval. */
function inspectHipparcosQuality(hip2Path, hips) {
  try {
    if (!Array.isArray(hips) || hips.length === 0 || hips.length > 10000
      || hips.some((hip) => !Number.isSafeInteger(hip) || hip <= 0 || hip > 0xffffffff)
      || new Set(hips).size !== hips.length) {
      throw coded('E_RANGE', 'HIP list must contain 1 to 10000 unique positive u32 IDs');
    }
    return loadNative().inspectHipparcosQuality(hip2Path, hips);
  } catch (error) {
    throw Engine._wrap(error);
  }
}

/** House astronomy (ARMC, true obliquity, ASC, MC) from a UT Julian date. */
function houseAnglesUt(jdUt, latitudeDeg, longitudeDegEast) {
  try {
    return loadNative().houseAnglesUt(jdUt, latitudeDeg, longitudeDegEast);
  } catch (error) {
    throw Engine._wrap(error);
  }
}

/**
 * Provider for `astrological-functions` (`calculateHouseAngles`): the caller
 * supplies UT1 and TT explicitly, so no time conversion happens here.
 */
function houseAngleProvider(historical) {
  return Object.freeze({
    calculateHouseAngles({ ut1JulianDay, ttJulianDay, latitudeDeg, longitudeDegEast }) {
      let r;
      try {
        const native = loadNative();
        r = historical
          ? native.experimentalHouseAnglesExplicit(ut1JulianDay, ttJulianDay, latitudeDeg, longitudeDegEast)
          : native.houseAnglesExplicit(ut1JulianDay, ttJulianDay, latitudeDeg, longitudeDegEast);
      } catch (error) {
        throw Engine._wrap(error);
      }
      return Object.freeze({
        model: historical ? 'EXPERIMENTAL_LONG_TERM_SIDEREAL_TIME' : 'IAU2006_2000B_APPROXIMATE_SIDEREAL_TIME',
        ut1JulianDay: r.ut1JulianDay,
        ttJulianDay: r.ttJulianDay,
        latitudeDeg: r.latitudeDeg,
        longitudeDegEast: r.longitudeDegEast,
        armcDeg: r.armcDeg,
        ascendantDeg: r.ascendantDeg,
        midheavenDeg: r.midheavenDeg,
        trueObliquityDeg: r.trueObliquityDeg,
        vertexDeg: r.vertexDeg,
        equatorialAscendantDeg: r.equatorialAscendantDeg,
        kochCoAscendantDeg: r.kochCoAscendantDeg,
        munkaseyCoAscendantDeg: r.munkaseyCoAscendantDeg,
        munkaseyPolarAscendantDeg: r.munkaseyPolarAscendantDeg,
      });
    },
  });
}

function createHouseAngleProvider() { return houseAngleProvider(false); }
/** Opt in to the experimental long-term UT1/TT orientation. No kernel needed. */
function createExperimentalHistoricalHouseAngleProvider() { return houseAngleProvider(true); }

/**
 * Lenient `swe_julday`: month, day and hour overflow arithmetically (month 13 is
 * January of the next year, day 0 is the day before, hour 25 is 1h of the next
 * day), year/month/day are truncated to integers and non-finite input gives NaN,
 * which is what the installed `swisseph` 0.5.17 does (observed, see
 * docs/MVP1_SWISSEPH_SHAPE_2026-11-16.md). The strict `julday` stays available.
 */
function lenientJulday(year, month, day, hour, gregorian) {
  const nums = [year, month, day, hour];
  if (!nums.every((v) => typeof v === 'number' && Number.isFinite(v))) return NaN;
  const y0 = Math.trunc(year);
  const m0 = Math.trunc(month) - 1;
  const y = y0 + Math.floor(m0 / 12);
  const m = ((m0 % 12) + 12) % 12 + 1;
  const firstOfMonth = julday(y, m, 1, 0, gregorian);
  return firstOfMonth + (Math.trunc(day) - 1) + hour / 24;
}

// The reference reports -2 ("no event") when the first event is more than about
// 26 hours after the start (measured: found at 1.0811 d, missed at 1.0855 d).
const SWISS_EVENT_WINDOW_DAYS = 26 / 24;

function withoutRflag(o) {
  const { rflag, ...rest } = o;
  return rest;
}

/** The reference's attribute set of swe_sol_eclipse_how / _where; Saros numbers are not computed (0). */
function solarHowShape(h, covered, centralityBit) {
  const shown = covered && h.diameterFraction > 0;
  const total = h.kind === 4 || h.kind === 8;
  return {
    rflag: shown ? h.kind | 128 | centralityBit : 0,
    solarDiameterFraction: shown ? h.diameterFraction : 0,
    lonarToSolarDiameterRatio: shown ? h.moonSunDiameterRatio : 0,
    solarDiscFraction: shown ? h.obscuration : 0,
    coreShadow: shown ? h.coreShadowKm : 0,
    azimuth: h.azimuthSouthDeg,
    trueAltitude: h.trueAltitudeDeg,
    apparentAltitude: h.apparentAltitudeDeg,
    moonToSunAngularDistance: h.separationDeg,
    eclipseMagnitude: shown ? (total ? h.moonSunDiameterRatio : h.diameterFraction) : 0,
    sarosNumber: 0,
    sarosMember: 0,
  };
}

/**
 * What one place sees of a lunar eclipse, with the reference's conventions: contacts
 * before moonrise or after moonset are 0, and a maximum that is not visible is replaced by
 * that instant. `null` when the Moon is down for the whole eclipse.
 */
function localLunarCircumstances(engine, e, lon, lat, height) {
  const z = (x) => (x === null || x === undefined ? 0 : x);
  const contacts = {
    partialBegin: z(e.partialBegin), partialEnd: z(e.partialEnd), totalBegin: z(e.totalBegin),
    totalEnd: z(e.totalEnd), penumbralBegin: e.penumbralBegin, penumbralEnd: e.penumbralEnd,
  };
  const bits = {
    partialBegin: 512, totalBegin: 1024, totalEnd: 2048, partialEnd: 4096,
    penumbralBegin: 8192, penumbralEnd: 16384,
  };
  const isUp = (t) => engine.lunarHowUt(t, lon, lat, height).apparentAltitudeDeg > 0;
  let rflag = 0;
  for (const [name, bit] of Object.entries(bits)) {
    if (contacts[name] && isUp(contacts[name])) rflag |= bit | 128;
  }
  if (isUp(e.maximum)) rflag |= 256 | 128;
  if (!(rflag & 128)) return null;

  const horizon = (event) => engine.riseTransUt(
    contacts.penumbralBegin - 0.001, constants.SE_MOON, event | constants.SE_BIT_DISC_BOTTOM,
    lon, lat, height, 0, 0, 2);
  const rise = horizon(constants.SE_CALC_RISE);
  const set = horizon(constants.SE_CALC_SET);
  const { penumbralBegin: first, penumbralEnd: last } = contacts;
  if (rise !== null && set !== null && set > rise && rise > last) return null;
  let maximum = e.maximum;
  let moonRise = 0;
  let moonSet = 0;
  // As the reference does, only when both events exist (near the poles one may be days away).
  if (rise !== null && set !== null) {
    const trueMaximum = maximum;
    if (rise > first && rise < last) {
      moonRise = rise;
      for (const name of Object.keys(bits)) if (contacts[name] && contacts[name] < rise) contacts[name] = 0;
    }
    if (set > first && set < last) {
      moonSet = set;
      for (const name of Object.keys(bits)) if (contacts[name] > set) contacts[name] = 0;
    }
    // A maximum that is not seen is reported at the set that precedes it, else at the rise that follows.
    if (moonSet && trueMaximum > moonSet) maximum = moonSet;
    else if (moonRise && trueMaximum < moonRise) maximum = moonRise;
  }
  const h = engine.lunarHowUt(maximum, lon, lat, height);
  const shape = lunarHowShape(h);
  return {
    rflag: rflag | h.kind, maximum,
    partialBegin: contacts.partialBegin, partialEnd: contacts.partialEnd,
    totalBegin: contacts.totalBegin, totalEnd: contacts.totalEnd,
    penumbralBegin: contacts.penumbralBegin, penumbralEnd: contacts.penumbralEnd,
    moonRise, moonSet,
    umbralMagnitude: shape.umbralMagnitude, penumbralMagnitude: shape.penumbralMagnitude,
    azimuth: shape.azimuth, trueAltitude: shape.trueAltitude, apparentAltitude: shape.apparentAltitude,
    moonDistanceFromOpposition: h.kind === 0 ? 0 : h.oppositionDistanceDeg, sarosNumber: 0, sarosMember: 0,
  };
}

function lunarHowShape(h) {
  return {
    // The reference clamps the umbral magnitude at 0 but lets the penumbral one go negative.
    umbralMagnitude: Math.max(0, h.umbralMagnitude), penumbralMagnitude: h.penumbralMagnitude,
    azimuth: h.azimuthSouthDeg, trueAltitude: h.trueAltitudeDeg, apparentAltitude: h.apparentAltitudeDeg,
  };
}

function eclipseTypeMatches(kind, wanted) {
  const typeBits = wanted & (4 | 8 | 16 | 32);
  if (typeBits && !(kind & typeBits)) return false;
  if ((wanted & 1) && !(kind & 1)) return false;
  if ((wanted & 2) && !(kind & 2)) return false;
  return true;
}

function coded(code, message) {
  const e = new Error(`${code}: ${message}`);
  e.code = code;
  return e;
}

/** Names of the bodies this engine computes, as the Swiss binding prints them. */
const BODY_NAMES_BY_NUMBER = BODY_NAMES;

/**
 * Swiss-shaped synchronous facade over an Engine, for the call shapes the
 * VirgoStars backend uses: `swe_julday`, `swe_revjul`, `swe_calc_ut`, `swe_calc`
 * (including `SE_ECL_NUT`) and `swe_get_planet_name`.
 *
 * Shape facts verified against the installed `swisseph` 0.5.17 (local probe):
 * result keys `longitude, latitude, distance, longitudeSpeed, latitudeSpeed,
 * distanceSpeed, rflag` and nothing else; speeds are 0 without `SEFLG_SPEED`;
 * failures return an object whose only enumerable key is `error`; a trailing
 * callback is invoked synchronously, before the call returns, and the call also
 * returns the result.
 *
 * Differences that are deliberate and visible:
 *  - `SEFLG_SWIEPH` (the flag the backend passes) is REJECTED unless the facade
 *    is created with `{ acceptSwiephFlag: true }`; then it is accepted as "use the
 *    configured DE441 file" and `rflag` never carries the SWIEPH bit.
 *  - Provenance (`timeSource`, `notes`) is NOT added to results unless the facade
 *    is created with `{ provenance: true }`, so that results have exactly the
 *    Swiss keys; the `Engine` methods always return it.
 *  - `SEFLG_MOSEPH`, helio/equatorial/topocentric/sidereal flags and bodies
 *    outside 0..9 return an `error` object; nothing is approximated.
 *  - The error object also carries a non-enumerable `code`.
 *  - Mars..Pluto are system barycenters (as in Swiss JPL mode).
 */
const HOUSE_SYSTEMS = Object.freeze({ V: 'vehlow', P: 'placidus', K: 'koch', R: 'regiomontanus', O: 'porphyry' });

function createSwissShapedFacade(engine, { acceptSwiephFlag = false, provenance = false, houseMethods = null, starCatalog = [], legacyEphePath = null } = {}) {
  if (legacyEphePath !== null && (typeof legacyEphePath !== 'string' || !legacyEphePath.trim())) {
    throw coded('E_RANGE', 'legacyEphePath must be a non-empty directory path');
  }
  // Catalog metadata is supplied by the caller, never inferred from HIP2 or a
  // third-party catalog. Reject ambiguous aliases when constructing the facade.
  if (!Array.isArray(starCatalog)) throw coded('E_CATALOG', 'starCatalog must be an array');
  const stars = new Map();
  for (const entry of starCatalog) {
    if (!entry || typeof entry.name !== 'string' || !entry.name.trim()
      || !(entry.displayName === undefined || (typeof entry.displayName === 'string' && entry.displayName.trim()))
      || !((Number.isSafeInteger(entry.hip) && entry.hip > 0 && entry.hip <= 0xffffffff && entry.astrometry === undefined && entry.sourceId === undefined)
        || (entry.hip === undefined && entry.astrometry !== undefined && typeof entry.sourceId === 'string' && entry.sourceId.trim()))
      || !(entry.radialVelocityKmS === null || (typeof entry.radialVelocityKmS === 'number' && Number.isFinite(entry.radialVelocityKmS)))
      || !(entry.magnitude === null || (typeof entry.magnitude === 'number' && Number.isFinite(entry.magnitude)))
      || !Array.isArray(entry.aliases) || entry.aliases.some((alias) => typeof alias !== 'string' || !alias.trim())) {
      throw coded('E_CATALOG', 'each star needs a name, HIP, aliases, explicit radialVelocityKmS and magnitude');
    }
    const lookupWarnings = validateLookupWarnings(entry.lookupWarnings, [entry.name, ...entry.aliases]);
    const astrometry=entry.astrometry === undefined ? undefined : validateExplicitAstrometry(entry.astrometry);
    const magnitudeInfo=validateMagnitudeInfo(entry.magnitudeInfo,entry.magnitude);
    const star = { name: entry.name.trim(), displayName: entry.displayName?.trim() ?? entry.name.trim(), hip: entry.hip, astrometry, radialVelocityKmS: entry.radialVelocityKmS, magnitude: entry.magnitude, lookupWarnings, magnitudeInfo };
    for (const name of [entry.name, ...entry.aliases]) {
      const key = name.trim().toLocaleLowerCase('en-US');
      if (stars.has(key)) throw coded('E_CATALOG', `duplicate star name or alias: ${name}`);
      stars.set(key, star);
    }
  }
  function findStar(name) {
    if (typeof name !== 'string' || !name.trim()) throw coded('E_STAR_NOT_FOUND', 'star name is required');
    const star = stars.get(name.trim().toLocaleLowerCase('en-US'));
    if (!star) throw coded('E_STAR_NOT_FOUND', `unknown star: ${name}`);
    return star;
  }
  function lookupWarning(star, name) {
    return star.lookupWarnings?.find(warning => warning.name.toLocaleLowerCase('en-US') === name.trim().toLocaleLowerCase('en-US'));
  }
  function deliver(args, result) {
    const callback = typeof args[args.length - 1] === 'function' ? args[args.length - 1] : null;
    if (callback) callback(result);
    return result;
  }

  function shape(r, flags = 0) {
    const equatorial = (flags & constants.SEFLG_EQUATORIAL) !== 0;
    const result = equatorial
      ? {
        rectAscension: r.xx[0], declination: r.xx[1], distance: r.xx[2],
        rectAscensionSpeed: r.xx[3], declinationSpeed: r.xx[4], distanceSpeed: r.xx[5],
        rflag: r.rflag,
      }
      : {
        longitude: r.xx[0], latitude: r.xx[1], distance: r.xx[2],
        longitudeSpeed: r.xx[3], latitudeSpeed: r.xx[4], distanceSpeed: r.xx[5],
        rflag: r.rflag,
      };
    if (provenance) {
      result.timeSource = r.timeSource;
      result.notes = r.notes;
    }
    return result;
  }

  function normalizeFlags(flags) {
    const f = flags | 0;
    if (f & constants.SEFLG_SWIEPH) {
      if (!acceptSwiephFlag) {
        const e = new Error('E_UNSUPPORTED_FLAG: SEFLG_SWIEPH asserts Swiss data files; this engine reads a DE441 file. Create the facade with acceptSwiephFlag to map it explicitly.');
        e.code = 'E_UNSUPPORTED_FLAG';
        throw e;
      }
      return f & ~constants.SEFLG_SWIEPH;
    }
    return f;
  }

  function guarded(fn) {
    try {
      return fn();
    } catch (error) {
      const { code, message } = parseError(error);
      const failure = { error: `${code}: ${message}` };
      Object.defineProperty(failure, 'code', { value: code, enumerable: false });
      return failure;
    }
  }

  function eclNut(tjdEt) {
    const n = loadNative().eclipticNutationTt(tjdEt);
    // Same slots as the Swiss binding: true obliquity, mean obliquity, nutation in
    // longitude, nutation in obliquity (all degrees); the other two are zero.
    return {
      longitude: n.trueObliquityDeg, latitude: n.meanObliquityDeg, distance: n.nutationLongitudeDeg,
      longitudeSpeed: n.nutationObliquityDeg, latitudeSpeed: 0, distanceSpeed: 0, rflag: 0,
    };
  }

  function checkEclipseFlags(ifl) {
    const f = normalizeFlags(ifl ?? 0);
    if ((f & ~constants.SEFLG_JPLEPH) !== 0) {
      throw coded('E_UNSUPPORTED_FLAG', `ephemeris flags ${f} are not supported by the eclipse functions`);
    }
  }

  return Object.freeze({
    ...constants,
    SE_ECL_NUT: -1,
    // Explicit compatibility bridge only: the Engine was configured separately;
    // accepting this exact legacy directory must never change its data source.
    swe_set_ephe_path: (directory) => {
      if (legacyEphePath === null || typeof directory !== 'string'
        || path.resolve(directory) !== path.resolve(legacyEphePath)) {
        throw coded('E_EPHEMERIS_FILE', 'legacy ephemeris directory is not explicitly configured or does not match');
      }
    },
    swe_julday: (year, month, day, hour, gregflag = constants.SE_GREG_CAL) =>
      lenientJulday(year, month, day, hour, gregflag === constants.SE_GREG_CAL),
    swe_revjul: (jd, gregflag = constants.SE_GREG_CAL) => revjul(jd, gregflag === constants.SE_GREG_CAL),
    swe_calc_ut: (...args) =>
      deliver(args, guarded(() => {
        const flags = normalizeFlags(args[2] ?? 0);
        return shape(engine.calcUt(args[0], args[1], flags), flags);
      })),
    swe_calc: (...args) =>
      deliver(args, guarded(() => {
        if (args[1] === -1) return eclNut(args[0]);
        const flags = normalizeFlags(args[2] ?? 0);
        return shape(engine.calcTdb(args[0], args[1], flags), flags);
      })),
    swe_fixstar_ut: (...args) =>
      deliver(args, guarded(() => {
        const star = findStar(args[0]);
        const flags = normalizeFlags(typeof args[2] === 'function' ? 0 : (args[2] ?? 0));
        const warning = lookupWarning(star, args[0]);
        const calculation = star.astrometry
          ? engine.fixstarExplicitUt(star.astrometry, star.radialVelocityKmS, args[1], flags)
          : engine.fixstarUt(star.hip, star.radialVelocityKmS, args[1], flags);
        return { name: star.displayName, ...shape(calculation, flags),
          ...(warning ? { compatibilityWarning: warning } : {}) };
      })),
    swe_fixstar_mag: (...args) =>
      deliver(args, guarded(() => {
        const star = findStar(args[0]);
        const warning = lookupWarning(star, args[0]);
        if (star.magnitude === null) {
          const detail = warning ? `; ${warning.code}: ${warning.detail}` : '';
          throw coded('E_STAR_MAGNITUDE', `magnitude unavailable for ${star.name}${detail}`);
        }
        return { name: star.displayName, magnitude: star.magnitude,
          ...(star.magnitudeInfo ? { magnitudeInfo: {...star.magnitudeInfo} } : {}),
          ...(warning ? { compatibilityWarning: warning } : {}) };
      })),
    swe_get_planet_name: (ipl) => ({ name: BODY_NAMES_BY_NUMBER[ipl] ?? String(ipl) }),
    // swe_houses(tjd_ut, geolat, geolon, hsys). The house systems are astrological methods and
    // live in astrological-functions: pass its `calculateHouseSetWithWarnings` as
    // `houseMethods.calculateHouseSetWithWarnings`; this package never depends on it.
    swe_houses: (...args) =>
      deliver(args, guarded(() => {
        const [jd, lat, lon, hsys] = args;
        const method = houseMethods && houseMethods.calculateHouseSetWithWarnings;
        if (typeof method !== 'function') {
          throw coded('E_UNSUPPORTED_BODY', 'swe_houses needs createSwissShapedFacade(engine, { houseMethods: { calculateHouseSetWithWarnings } }) from astrological-functions');
        }
        const key = HOUSE_SYSTEMS[hsys];
        if (!key) {
          throw coded('E_UNSUPPORTED_FLAG', `house system ${JSON.stringify(hsys)} is not available (V, P, K, R, O); the reference silently falls back to Placidus for unknown letters, this engine refuses`);
        }
        if (![jd, lat, lon].every((v) => typeof v === 'number' && Number.isFinite(v))) {
          throw coded('E_RANGE', 'swe_houses needs finite numbers for tjd_ut, geolat and geolon');
        }
        const angles = engine.houseAnglesUt(jd, lat, lon);
        const set = method({
          datetimeUtc: new Date(Math.round((jd - 2440587.5) * 86400000)).toISOString(),
          birthTimeKnown: true,
          ut1JulianDay: jd,
          ttJulianDay: angles.ttJulianDay,
          latitudeDeg: lat,
          longitudeDegEast: lon,
          engineVersion: 'virgostars-ephemeris-node',
          kernelSetId: 'not-applicable-sidereal-time-only',
          timeModel: 'UT1_EQUALS_UT_INPUT',
        }, createHouseAngleProvider());
        const system = set.houses[key];
        if (system.status === 'UNAVAILABLE') {
          throw coded('E_CALC', `houses are undefined for this geometry (${system.reason}) and no substitute exists`);
        }
        const result = {
          house: [...system.cuspsDeg],
          ascendant: set.angles.ascendantDeg,
          mc: set.angles.midheavenDeg,
          armc: set.angles.armcDeg,
          vertex: angles.vertexDeg,
          equatorialAscendant: angles.equatorialAscendantDeg,
          kochCoAscendant: angles.kochCoAscendantDeg,
          munkaseyCoAscendant: angles.munkaseyCoAscendantDeg,
          munkaseyPolarAscendant: angles.munkaseyPolarAscendantDeg,
        };
        const metadata = { warnings: [...set.warnings], status: system.status, timeSource: angles.timeSource };
        if (provenance) Object.assign(result, metadata);
        else Object.defineProperties(result, Object.fromEntries(Object.entries(metadata).map(([name, value]) =>
          [name, { value, enumerable: false, writable: false, configurable: false }])));
        return result;
      })),
    // swe_houses_pos(armc, geolat, eps, hsys, lon, lat): Placidus only.
    swe_houses_pos: (...args) =>
      deliver(args, guarded(() => {
        const [armc, lat, eps, hsys, lon, eclLat] = args;
        const method = houseMethods && houseMethods.calculatePlacidusHousePosition;
        if (typeof method !== 'function') {
          throw coded('E_UNSUPPORTED_BODY', 'swe_houses_pos needs houseMethods.calculatePlacidusHousePosition from astrological-functions');
        }
        if (hsys !== 'P') throw coded('E_UNSUPPORTED_FLAG', `house system ${JSON.stringify(hsys)} has no position method here (only 'P')`);
        let r;
        try {
          r = method({
            armcDeg: armc, latitudeDeg: lat, trueObliquityDeg: eps,
            eclipticLongitudeDeg: lon, eclipticLatitudeDeg: eclLat ?? 0,
            frame: 'ECLIPTIC_OF_DATE', zodiac: 'TROPICAL', birthTimeKnown: true,
            // Required by the contract, not used by the position and not part of the result.
            datetimeUtc: '2000-01-01T12:00:00Z',
            source: {
              engineVersion: 'virgostars-ephemeris-node', kernelSetId: 'not-applicable', timeModel: 'NOT_USED',
              corrections: 'CALLER_SUPPLIED', center: 'EARTH', observerLongitudeDegEast: 0,
            },
          });
        } catch (error) {
          if (error && error.code === 'CIRCUMPOLAR_POSITION_UNAVAILABLE') {
            throw coded('E_POSITION_UNAVAILABLE', 'Placidus position has no distinct rising and setting semi-arcs');
          }
          throw error;
        }
        if (!r || typeof r.housePosition !== 'number' || !Number.isFinite(r.housePosition)
          || r.housePosition < 1 || r.housePosition >= 13) {
          throw coded('E_CALC', 'house method returned an invalid Placidus position');
        }
        return { housePosition: r.housePosition };
      })),
    // swe_sol_eclipse_when_glob(tjd_ut, ifl, ifltype, backward[, cb])
    swe_sol_eclipse_when_glob: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ifl, ifltype, backward] = args;
        checkEclipseFlags(ifl);
        const wanted = (ifltype | 0) & 0x3f;
        let t = jd;
        for (let guard = 0; guard < 400; guard += 1) {
          const e = engine.solarEclipseUt(t, Boolean(backward));
          if (eclipseTypeMatches(e.kind, wanted)) {
            const z = (x) => (x === null || x === undefined ? 0 : x);
            return {
              rflag: e.kind, maximum: e.maximum, noon: e.noon, begin: e.partialBegin, end: e.partialEnd,
              totalBegin: z(e.totalBegin), totalEnd: z(e.totalEnd), centerBegin: z(e.centerBegin), centerEnd: z(e.centerEnd),
            };
          }
          t = e.maximum + (backward ? -20 : 20);
        }
        throw coded('E_CALC', 'no eclipse of the requested type found within 400 eclipses');
      })),
    // swe_lun_eclipse_when(tjd_ut, ifl, ifltype, backward[, cb])
    swe_lun_eclipse_when: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ifl, ifltype, backward] = args;
        checkEclipseFlags(ifl);
        const wanted = (ifltype | 0) & 0x54; // total 4, partial 16, penumbral 64
        let t = jd;
        for (let guard = 0; guard < 400; guard += 1) {
          const e = engine.lunarEclipseUt(t, Boolean(backward));
          if (!wanted || (e.kind & wanted) !== 0) {
            const z = (x) => (x === null || x === undefined ? 0 : x);
            return {
              rflag: e.kind, maximum: e.maximum, partialBegin: z(e.partialBegin), partialEnd: z(e.partialEnd),
              totalBegin: z(e.totalBegin), totalEnd: z(e.totalEnd),
              penumbralBegin: e.penumbralBegin, penumbralEnd: e.penumbralEnd,
            };
          }
          t = e.maximum + (backward ? -20 : 20);
        }
        throw coded('E_CALC', 'no eclipse of the requested type found within 400 eclipses');
      })),
    // swe_lun_eclipse_how(tjd_ut, ifl, geolon, geolat, geoalt[, cb])
    swe_lun_eclipse_how: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ifl, lon, lat, alt] = args;
        checkEclipseFlags(ifl);
        const h = engine.lunarHowUt(jd, lon, lat, alt ?? 0);
        const rflag = h.kind !== 0 && h.apparentAltitudeDeg > 0 ? h.kind : 0;
        const shape = lunarHowShape(h);
        return {
          rflag, umbralMagnitude: shape.umbralMagnitude, penumbralMagnitude: shape.penumbralMagnitude,
          azimuth: shape.azimuth, trueAltitude: shape.trueAltitude, apparentAltitude: shape.apparentAltitude,
          oppositeDegreeDist: h.kind === 0 ? 0 : h.oppositionDistanceDeg, magnitude: shape.umbralMagnitude, sarosNumber: 0, sarosMember: 0,
        };
      })),
    // swe_lun_eclipse_when_loc(tjd_ut, ifl, geolon, geolat, geoalt, backward[, cb])
    swe_lun_eclipse_when_loc: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ifl, lon, lat, alt, backward] = args;
        checkEclipseFlags(ifl);
        const height = alt ?? 0;
        let start = jd;
        for (let guard = 0; guard < 100; guard += 1) {
          const e = engine.lunarEclipseUt(start, Boolean(backward));
          start = e.maximum + (backward ? -20 : 20);
          const found = localLunarCircumstances(engine, e, lon, lat, height);
          if (found) return found;
        }
        throw coded('E_CALC', 'no lunar eclipse visible from this place within 100 eclipses');
      })),
    // swe_sol_eclipse_how(tjd_ut, ifl, geolon, geolat, geoalt[, cb])
    swe_sol_eclipse_how: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ifl, lon, lat, alt] = args;
        checkEclipseFlags(ifl);
        const h = engine.solarHowUt(jd, lon, lat, alt ?? 0);
        return solarHowShape(h, h.kind !== 0 && h.apparentAltitudeDeg > 0, h.axisPiercesGlobe ? 1 : 2);
      })),
    // swe_sol_eclipse_where(tjd_ut, ifl[, cb])
    swe_sol_eclipse_where: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ifl] = args;
        checkEclipseFlags(ifl);
        const w = engine.solarWhereUt(jd);
        const h = w.how;
        let rflag = 0;
        if (h.diameterFraction > 0) {
          if (w.central) rflag = (h.coreShadowKm < 0 ? 4 : 8) | 1;
          else if (w.umbraTouchesGlobe) rflag = (w.umbraIsTotal ? 4 : 8) | 2;
          else rflag = 16 | 2;
        }
        const out = solarHowShape(h, h.diameterFraction > 0, 0);
        return { rflag, longitude: w.longitude, latitude: w.latitude, ...withoutRflag(out) };
      })),
    // swe_sol_eclipse_when_loc(tjd_ut, ifl, geolon, geolat, geoalt, backward[, cb])
    swe_sol_eclipse_when_loc: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ifl, lon, lat, alt, backward] = args;
        checkEclipseFlags(ifl);
        const height = alt ?? 0;
        const r = engine.solarWhenLocUt(jd, lon, lat, height, Boolean(backward));
        const up = (a) => a !== null && a !== undefined && a > 0;
        // When the Sun is not up at the maximum but rises or sets (lower limb) during the
        // eclipse, the reference reports that instant as the maximum, with its circumstances.
        const maxVisible = up(r.how.apparentAltitudeDeg);
        let maxT = r.maximum;
        let how = r.how;
        if (!maxVisible) {
          for (const event of [constants.SE_CALC_RISE, constants.SE_CALC_SET]) {
            const t = engine.riseTransUt(r.first - 0.001, 0, event | constants.SE_BIT_DISC_BOTTOM, lon, lat, height, 0, 0, 1);
            if (t !== null && t > r.first && t < r.fourth) {
              maxT = t;
              how = engine.solarHowUt(t, lon, lat, height);
              break;
            }
          }
        }
        // Bit 2 (non-central) says that the axis misses the globe at the reported instant.
        let rflag = how.kind | (how.axisPiercesGlobe ? 0 : 2);
        const visible = [up(r.firstAltitude), up(r.secondAltitude), up(r.thirdAltitude), up(r.fourthAltitude)];
        if (maxVisible || visible.some(Boolean)) rflag |= 128;
        if (maxVisible) rflag |= 256;
        [512, 1024, 2048, 4096].forEach((bit, i) => { if (visible[i]) rflag |= bit; });
        const z = (x) => (x === null || x === undefined ? 0 : x);
        return {
          rflag, maximum: maxT, first: r.first, second: z(r.second), third: z(r.third), forth: r.fourth,
          ...withoutRflag(solarHowShape(how, true, 0)),
        };
      })),
    // swe_azalt(tjd_ut, calc_flag, geolon, geolat, geoalt, atpress, attemp, x0, x1, x2[, cb])
    swe_azalt: (...args) =>
      deliver(args, guarded(() => {
        const [jd, flag, lon, lat, alt, pressure, temperature, x0, x1] = args;
        if (flag !== constants.SE_ECL2HOR && flag !== constants.SE_EQU2HOR) {
          throw coded('E_RANGE', `calc_flag must be SE_ECL2HOR (0) or SE_EQU2HOR (1), got ${flag}`);
        }
        const r = engine.azaltUt(jd, flag === constants.SE_EQU2HOR, lon, lat, alt ?? 0, pressure ?? 0, temperature ?? 0, x0, x1);
        const result = {
          azimuth: r.azimuthSouthDeg, trueAltitude: r.trueAltitudeDeg, apparentAltitude: r.apparentAltitudeDeg,
        };
        if (provenance) result.timeSource = r.timeSource;
        return result;
      })),
    // swe_azalt_rev(tjd_ut, calc_flag, geolon, geolat, geoalt, azimuth(south), trueAltitude[, cb])
    swe_azalt_rev: (...args) =>
      deliver(args, guarded(() => {
        const [jd, flag, lon, lat, , azimuth, altitude] = args;
        if (flag !== constants.SE_HOR2ECL && flag !== constants.SE_HOR2EQU) {
          throw coded('E_RANGE', `calc_flag must be SE_HOR2ECL (0) or SE_HOR2EQU (1), got ${flag}`);
        }
        const r = engine.azaltRevUt(jd, flag === constants.SE_HOR2EQU, lon, lat, azimuth, altitude);
        // The reference binding names its two outputs azimuth/trueAltitude even for ecliptic/equatorial results.
        const result = { azimuth: r.x0Deg, trueAltitude: r.x1Deg };
        if (provenance) result.timeSource = r.timeSource;
        return result;
      })),
    swe_refrac: (...args) =>
      deliver(args, guarded(() => {
        const [altitude, pressure, temperature, flag] = args;
        return { refraction: refrac(altitude, pressure, temperature, flag !== constants.SE_APP_TO_TRUE) };
      })),
    swe_refrac_extended: (...args) =>
      deliver(args, guarded(() => {
        const [altitude, geoalt, pressure, temperature, lapse, flag] = args;
        const toApparent = flag !== constants.SE_APP_TO_TRUE;
        const r = refracExtended(altitude, geoalt, pressure, temperature, lapse, toApparent);
        return {
          refraction: toApparent ? r.apparentAltitudeDeg : r.trueAltitudeDeg,
          trueAltitude: r.trueAltitudeDeg, apparentAltitude: r.apparentAltitudeDeg, horizonDip: r.dipDeg,
        };
      })),
    // swe_rise_trans(tjd_ut, ipl, starname, epheflag, rsmi, geolon, geolat, geoalt, atpress, attemp[, cb])
    swe_rise_trans: (...args) =>
      deliver(args, guarded(() => {
        const [jd, ipl, starname, epheflag, rsmi, lon, lat, alt, pressure, temperature] = args;
        if (typeof starname !== 'string' || typeof epheflag !== 'number' || typeof rsmi !== 'number') {
          throw coded('E_RANGE', 'swe_rise_trans expects (tjd_ut, ipl, starname, epheflag, rsmi, geolon, geolat, geoalt, atpress, attemp); this call has a different shape');
        }
        if (starname !== '') {
          throw coded('E_UNSUPPORTED_BODY', 'rise/set of fixed stars is not implemented');
        }
        const eflag = normalizeFlags(epheflag);
        if ((eflag & ~constants.SEFLG_JPLEPH) !== 0) {
          throw coded('E_UNSUPPORTED_FLAG', `ephemeris flags ${eflag} are not supported by swe_rise_trans`);
        }
        const t = engine.riseTransUt(jd, ipl, rsmi, lon, lat, alt ?? 0, pressure ?? 0, temperature ?? 0, SWISS_EVENT_WINDOW_DAYS);
        return { name: '', transitTime: t === null ? -2 : t };
      })),
  });
}

/** Plain-model refraction (`swe_refrac`): altitude after refraction, degrees. */
function refrac(altitudeDeg, pressureHpa, temperatureC, toApparent = true) {
  try {
    return loadNative().refrac(altitudeDeg, pressureHpa, temperatureC, Boolean(toApparent));
  } catch (error) {
    throw Engine._wrap(error);
  }
}

/** Extended-model refraction (`swe_refrac_extended`, used by azalt and rise/set). */
function refracExtended(altitudeDeg, heightM, pressureHpa, temperatureC, lapseRate, toApparent = true) {
  try {
    const r = loadNative().refracExtended(
      altitudeDeg, heightM, pressureHpa, temperatureC, lapseRate, Boolean(toApparent));
    return { trueAltitudeDeg: r.trueAltitudeDeg, apparentAltitudeDeg: r.apparentAltitudeDeg, dipDeg: r.dipDeg };
  } catch (error) {
    throw Engine._wrap(error);
  }
}

module.exports = {
  Engine,
  refrac,
  refracExtended,
  julday,
  experimentalEspenakMeeus2006DeltaT,
  lenientJulday,
  revjul,
  houseAnglesUt,
  createHouseAngleProvider,
  createExperimentalHistoricalHouseAngleProvider,
  constants,
  createSwissShapedFacade,
  createHouseDiagnosticSession,
  prepareStarCatalog,
  auditStarCatalogCoverage,
  inspectHipparcosQuality,
  loadNative,
};
