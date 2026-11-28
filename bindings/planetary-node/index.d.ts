// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): types for the Node planetary v1 interface.
export type Planet = 'Sun' | 'Moon' | 'Mercury' | 'Venus' | 'MarsBarycenter' | 'JupiterBarycenter'
  | 'SaturnBarycenter' | 'UranusBarycenter' | 'NeptuneBarycenter' | 'PlutoBarycenter';
export const PLANETS: readonly Planet[];
export type LunarPoint = 'MeanNode' | 'TrueNode' | 'MeanApogee' | 'OsculatingApogee';
export const LUNAR_POINTS: readonly LunarPoint[];
export interface Ut1Time {
  jdUt1: number;
  deltaTSeconds: number;
  uncertaintySeconds: number;
  source: string;
}
export interface Epoch {
  jdUt1: number; jdTt: number; jdTdb: number; deltaTSeconds: number;
  uncertaintySeconds: number; deltaTSource: string;
}
/** Apparent geocentric directions in degrees, distance in AU; compatibility rates per TDB day. */
export interface Position {
  target: Planet;
  eclipticLongitudeDeg: number; eclipticLatitudeDeg: number; distanceAu: number;
  rightAscensionDeg: number; declinationDeg: number;
  compatibilityLongitudeDegPerTdbDay: number; compatibilityLatitudeDegPerTdbDay: number;
  compatibilityDistanceAuPerTdbDay: number; radialCorrectionApplied: boolean;
}
export interface PlanetarySet { epoch: Epoch; positions: Position[] }
/** Coordinates in degrees/AU, rates per TDB day, in the documented true frame of date. */
export interface Coordinates {
  longitudeDeg: number; latitudeDeg: number; distanceAu: number;
  longitudeRateDegPerTdbDay: number; latitudeRateDegPerTdbDay: number; distanceRateAuPerTdbDay: number;
}
export interface LunarPosition { target: LunarPoint; ecliptic: Coordinates; equatorial: Coordinates }
export interface LunarSet { epoch: Epoch; positions: LunarPosition[] }
export interface ModernPlanetPosition { target: Planet; ecliptic: Coordinates; equatorial: Coordinates }
export interface ModernPlanetSet { epoch: Epoch; positions: ModernPlanetPosition[] }
export interface ChironPosition { epoch: Epoch; ecliptic: Coordinates; equatorial: Coordinates }
export interface StarPosition { epoch: Epoch; ecliptic: Coordinates; solarDeflection: boolean }
/** Barycentric ICRS catalog values; properMotionRaCosDecMasPerYear is μα*. */
export interface StarAstrometry {
  epochTdb: number; rightAscensionDeg: number; declinationDeg: number;
  properMotionRaCosDecMasPerYear: number; properMotionDecMasPerYear: number;
  parallaxMas: number; radialVelocityKmPerSecond: number;
}
export interface CatalogAstrometry extends Omit<StarAstrometry, 'radialVelocityKmPerSecond'> {
  radialVelocityKmPerSecond?: number | null;
}
export interface StarRecord {
  name: string; identifier: string; aliases: string[]; provenance: string;
  astrometry?: CatalogAstrometry | null;
}
export interface CatalogPosition {
  name: string; identifier: string; provenance: string; radialVelocityAssumedZero: boolean; position: StarPosition;
}
/** Indexes explicit records or the separately attributed bundled IAU/HIP2 subset. */
export class StarCatalog {
  /** IAU names with strict-filtered HIP2 astrometry and nine documented exceptions. */
  static builtin(): StarCatalog;
  constructor(records: StarRecord[]);
  readonly length: number;
  candidates(name: string): StarRecord[];
  lookup(name: string): StarRecord;
  calculateUt1(engine: PlanetaryEngine, name: string, missingVelocity: 'reject' | 'assumeZero',
    solarDeflection: boolean, time: Ut1Time): CatalogPosition;
}
/** Code and optional failed target are stable; diagnostic messages are not. */
export class PlanetaryError extends Error {
  constructor(code: string, message: string, target?: Planet | null, cause?: unknown);
  readonly code: string;
  readonly target: Planet | null;
}
export class PlanetaryEngine {
  constructor(de441Path: string);
  calculateUt1(targets: readonly Planet[], time: Ut1Time): PlanetarySet;
  loadChiron(spkPath: string): void;
  calculateLunarPointsUt1(targets: readonly LunarPoint[], time: Ut1Time): LunarSet;
  calculateModernPlanetsUt1(targets: readonly Planet[], time: Ut1Time): ModernPlanetSet;
  calculateChironUt1(time: Ut1Time): ChironPosition;
  calculateStarUt1(astrometry: StarAstrometry, solarDeflection: boolean, time: Ut1Time): StarPosition;
  /** Release the DE441 file; repeated calls are safe. */
  close(): void;
}
