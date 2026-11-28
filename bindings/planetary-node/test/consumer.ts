// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): check the public TypeScript surface.
import { PLANETS, PlanetaryEngine, PlanetaryError, type Planet, type PlanetarySet } from '../index';
const engine = new PlanetaryEngine('external-de441.eph');
const result: PlanetarySet = engine.calculateUt1(PLANETS, {
  jdUt1: 2451545, deltaTSeconds: 64, uncertaintySeconds: 2, source: 'example'
});
const body: Planet = result.positions[0].target;
const rate: number = result.positions[0].compatibilityLongitudeDegPerTdbDay;
const source: string = result.epoch.deltaTSource;
const error = new PlanetaryError('CALCULATION', 'example');
const code: string = error.code;
engine.close();
void [body, rate, source, code];
// @ts-expect-error Earth is not a supported v1 target.
engine.calculateUt1(['Earth'], { jdUt1: 1, deltaTSeconds: 1, uncertaintySeconds: 1, source: 'x' });
// @ts-expect-error Explicit ΔT provenance is required.
engine.calculateUt1(['Sun'], { jdUt1: 1, deltaTSeconds: 1, uncertaintySeconds: 1 });
