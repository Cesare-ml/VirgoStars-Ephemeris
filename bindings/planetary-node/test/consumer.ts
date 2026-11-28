// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): check the public TypeScript surface.
import { PLANETS, LUNAR_POINTS, PlanetaryEngine, PlanetaryError, StarCatalog, type Planet, type PlanetarySet, type StarAstrometry } from '../index';
const engine = new PlanetaryEngine('external-de441.eph');
const result: PlanetarySet = engine.calculateUt1(PLANETS, {
  jdUt1: 2451545, deltaTSeconds: 64, uncertaintySeconds: 2, source: 'example'
});
const body: Planet = result.positions[0].target;
const rate: number = result.positions[0].compatibilityLongitudeDegPerTdbDay;
const source: string = result.epoch.deltaTSource;
const error = new PlanetaryError('CALCULATION', 'example');
const code: string = error.code;
const time = { jdUt1: 2451545, deltaTSeconds: 64, uncertaintySeconds: 2, source: 'example' };
const star: StarAstrometry = { epochTdb: 2451545, rightAscensionDeg: 90, declinationDeg: 20,
  properMotionRaCosDecMasPerYear: 10, properMotionDecMasPerYear: -20,
  parallaxMas: 10, radialVelocityKmPerSecond: 5 };
const lunarLongitude: number = engine.calculateLunarPointsUt1(LUNAR_POINTS, time).positions[0].ecliptic.longitudeDeg;
const planetLongitude: number = engine.calculateModernPlanetsUt1(PLANETS, time).positions[0].ecliptic.longitudeDeg;
engine.loadChiron('chiron.bsp');
const chironDistance: number = engine.calculateChironUt1(time).ecliptic.distanceAu;
const stellarLongitude: number = engine.calculateStarUt1(star, true, time).ecliptic.longitudeDeg;
const catalog = new StarCatalog([{ name: 'Example', identifier: 'FIC 1', aliases: [], provenance: 'test', astrometry: star }]);
const catalogPosition = catalog.calculateUt1(engine, 'Example', 'reject', false, time);
const catalogLongitude: number = catalogPosition.position.ecliptic.longitudeDeg;
engine.close();
void [body, rate, source, code, lunarLongitude, planetLongitude, chironDistance, stellarLongitude, catalogLongitude];
// @ts-expect-error Earth is not a supported v1 target.
engine.calculateUt1(['Earth'], { jdUt1: 1, deltaTSeconds: 1, uncertaintySeconds: 1, source: 'x' });
// @ts-expect-error Explicit ΔT provenance is required.
engine.calculateUt1(['Sun'], { jdUt1: 1, deltaTSeconds: 1, uncertaintySeconds: 1 });
// @ts-expect-error Solar deflection must be selected explicitly.
engine.calculateStarUt1(star, time);
// @ts-expect-error Earth is not a lunar point.
engine.calculateLunarPointsUt1(['Earth'], time);
// @ts-expect-error Missing radial velocity behavior must be explicit.
catalog.calculateUt1(engine, 'Example', 'guess', false, time);
