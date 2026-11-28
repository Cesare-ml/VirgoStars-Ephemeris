// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): types for the Node planetary v1 interface.
export type Planet = 'Sun' | 'Moon' | 'Mercury' | 'Venus' | 'MarsBarycenter' | 'JupiterBarycenter'
  | 'SaturnBarycenter' | 'UranusBarycenter' | 'NeptuneBarycenter' | 'PlutoBarycenter';
export const PLANETS: readonly Planet[];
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
/** Code and optional failed target are stable; diagnostic messages are not. */
export class PlanetaryError extends Error {
  constructor(code: string, message: string, target?: Planet | null, cause?: unknown);
  readonly code: string;
  readonly target: Planet | null;
}
export class PlanetaryEngine {
  constructor(de441Path: string);
  calculateUt1(targets: readonly Planet[], time: Ut1Time): PlanetarySet;
  /** Release the DE441 file; repeated calls are safe. */
  close(): void;
}
