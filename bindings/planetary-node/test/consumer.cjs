// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): isolated process consumer, no server or network.
'use strict';
const { PlanetaryEngine } = require(process.env.PLANETARY_NODE_MODULE);
const engine = new PlanetaryEngine(process.env.DE441_PATH);
const input = JSON.parse(process.argv[2]);
try {
  const result = engine.calculateUt1(input.targets, input.time);
  process.stdout.write(JSON.stringify({ ok: true, result }));
} catch (error) {
  process.stdout.write(JSON.stringify({ ok: false, code: error.code, target: error.target }));
} finally {
  engine.close();
}
