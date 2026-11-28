// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): verify Node planetary contract and Rust parity.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { mkdtempSync, mkdirSync, writeFileSync, copyFileSync, unlinkSync, rmdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const require = createRequire(import.meta.url);
const { PlanetaryEngine, PlanetaryError, PLANETS } = require('../index.js');
const synthetic = require('./synthetic.cjs');
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const time = jdUt1 => ({ jdUt1, deltaTSeconds: 64, uncertaintySeconds: 2, source: 'test reference' });
const fail = code => error => error instanceof PlanetaryError && error.code === code;
function fixture(fn) {
  const dir = mkdtempSync(join(tmpdir(), 'vse-v1-node-'));
  const file = join(dir, 'synthetic.eph');
  try { writeFileSync(file, synthetic()); return fn(file); }
  finally { unlinkSync(file); rmdirSync(dir); }
}
const keys = ['eclipticLongitudeDeg','eclipticLatitudeDeg','distanceAu','rightAscensionDeg',
  'declinationDeg','compatibilityLongitudeDegPerTdbDay','compatibilityLatitudeDegPerTdbDay',
  'compatibilityDistanceAuPerTdbDay'];
function parity(file, jd) {
  const rust = spawnSync('cargo', ['run', '--quiet', '--locked', '--offline', '--example', 'reference', '--', String(jd)],
    { cwd: root, env: {...process.env, DE441_PATH: file}, encoding: 'utf8', shell: process.platform === 'win32' });
  assert.equal(rust.status, 0, rust.stderr);
  const lines = rust.stdout.trim().split(/\r?\n/).map(line => line.split(','));
  const engine = new PlanetaryEngine(file);
  const set = engine.calculateUt1(PLANETS, time(jd));
  engine.close();
  const [ut1, tt, tdb, delta, uncertainty, source] = lines.shift();
  assert.deepEqual(set.epoch, {jdUt1: Number(ut1), jdTt: Number(tt), jdTdb: Number(tdb),
    deltaTSeconds: Number(delta), uncertaintySeconds: Number(uncertainty), deltaTSource: source});
  assert.equal(lines.length, 10);
  for (let i = 0; i < 10; i++) {
    const [target, ...fields] = lines[i];
    const position = set.positions[i];
    assert.equal(position.target, target);
    keys.forEach((key, n) => assert.equal(position[key], Number(fields[n]), `${target} ${key}`));
    assert.equal(position.radialCorrectionApplied, fields[8] === 'true');
  }
}
function runConsumer(file, jd) {
  const dir = mkdtempSync(join(tmpdir(), 'vse-v1-consumer-'));
  const entry = join(dir, 'consumer.cjs');
  try {
    copyFileSync(join(root, 'test', 'consumer.cjs'), entry);
    const request = JSON.stringify({targets:['Sun','Moon'], time:time(jd)});
    const child = spawnSync(process.execPath, [entry, request], {
      cwd: dir, encoding:'utf8', env:{...process.env, PLANETARY_NODE_MODULE:root, DE441_PATH:file}
    });
    assert.equal(child.status, 0, child.stderr);
    return JSON.parse(child.stdout);
  } finally { unlinkSync(entry); rmdirSync(dir); }
}
test('offline synthetic DE441 matches the Rust v1 interface for every mapped field', () => {
  fixture(file => parity(file, 2461355));
});
test('missing and corrupt native addons report different errors', () => {
  const dir = mkdtempSync(join(tmpdir(), 'vse-v1-loader-'));
  const index = join(dir, 'index.js');
  const nativeDir = join(dir, 'native');
  const binary = join(nativeDir, 'virgostars_planetary.node');
  try {
    copyFileSync(join(root, 'index.js'), index);
    const isolated = createRequire(index)(index);
    assert.throws(() => new isolated.PlanetaryEngine('external.eph'), error => error.code === 'NATIVE_MISSING');
    mkdirSync(nativeDir);
    writeFileSync(binary, 'not an addon');
    assert.throws(() => new isolated.PlanetaryEngine('external.eph'), error => error.code === 'NATIVE_LOAD');
    unlinkSync(binary); rmdirSync(nativeDir);
  } finally {
    try { unlinkSync(binary); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    try { rmdirSync(nativeDir); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    unlinkSync(index); rmdirSync(dir);
  }
});
test('input, missing coverage and file errors are explicit and no partial result is returned', () => {
  assert.ok(Object.isFrozen(PLANETS));
  assert.throws(() => new PlanetaryEngine(''), fail('INVALID_ARGUMENT'));
  fixture(file => {
    assert.throws(() => new PlanetaryEngine(file + '.missing'), fail('EPHEMERIS_FILE'));
    const e = new PlanetaryEngine(file);
    assert.throws(() => e.calculateUt1([], time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateUt1(['Sun','Sun'], time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateUt1(['Earth'], time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateUt1(new Array(1), time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateUt1(Array(11).fill('Sun'), time(2461355)), fail('INVALID_TARGETS'));
    assert.throws(() => e.calculateUt1(PLANETS, {...time(2461355), source:' '}), fail('INVALID_SOURCE'));
    assert.throws(() => e.calculateUt1(PLANETS, {...time(2461355), deltaTSeconds:NaN}), fail('INVALID_TIME'));
    assert.throws(() => e.calculateUt1(PLANETS, {...time(2461355), uncertaintySeconds:-1}), fail('INVALID_TIME'));
    assert.throws(() => e.calculateUt1(PLANETS, time(1e9)), fail('OUT_OF_RANGE'));
    assert.throws(() => e.calculateUt1(['Moon','Sun'], time(2451545)), error =>
      fail('CALCULATION')(error) && error.target === 'Moon');
    const set = e.calculateUt1(['PlutoBarycenter','Moon','Sun'], time(2461355));
    assert.deepEqual(set.positions.map(p => p.target), ['PlutoBarycenter','Moon','Sun']);
    assert.equal(set.epoch.deltaTSource, 'test reference');
    e.close(); e.close();
    assert.throws(() => e.calculateUt1(PLANETS, time(2461355)), fail('ENGINE_CLOSED'));
  });
});
test('separate consumer process receives typed results and fails closed without coverage', () => {
  fixture(file => {
    const success = runConsumer(file, 2461355);
    assert.equal(success.ok, true);
    assert.deepEqual(success.result.positions.map(p => p.target), ['Sun','Moon']);
    assert.equal(success.result.epoch.deltaTSource, 'test reference');
    assert.deepEqual(runConsumer(file, 2451545), {ok:false, code:'CALCULATION', target:'Sun'});
  });
});
test('full DE441 matches Rust at ancient, modern and future samples', {skip: !process.env.DE441_PATH}, () => {
  for (const jd of [1500000, 2451545, 3000000]) parity(process.env.DE441_PATH, jd);
  const client = runConsumer(process.env.DE441_PATH, 2451545);
  assert.equal(client.ok, true);
  assert.deepEqual(client.result.positions.map(p => p.target), ['Sun', 'Moon']);
  assert.deepEqual(runConsumer(process.env.DE441_PATH, 1e9), {ok:false, code:'OUT_OF_RANGE', target:null});
});
test('full DE441 covers the exact UT1 interval endpoints and rejects outside', {skip: !process.env.DE441_PATH}, () => {
  const engine = new PlanetaryEngine(process.env.DE441_PATH);
  const values = new Float64Array([3182029.5]);
  new BigUint64Array(values.buffer)[0] -= 1n;
  const boundaryTime = jdUt1 => ({jdUt1, deltaTSeconds: 0, uncertaintySeconds: 0, source: 'fictional boundary'});
  for (const jd of [-3026727.5, values[0]]) {
    const result = engine.calculateUt1(PLANETS, boundaryTime(jd));
    assert.equal(result.positions.length, 10);
    assert.ok(result.positions.every(position => Number.isFinite(position.eclipticLongitudeDeg)));
  }
  for (const jd of [-3026728, 3182029.5]) {
    assert.throws(() => engine.calculateUt1(PLANETS, boundaryTime(jd)), fail('OUT_OF_RANGE'));
  }
  engine.close();
});
test('existing backend and planetary adapter run side by side in an isolated process',
  {skip: !(process.env.DE441_PATH && process.env.BACKEND_ASTROLOGY_FUNC)}, () => {
    const dir = mkdtempSync(join(tmpdir(), 'vse-backend-shadow-'));
    const entry = join(dir, 'backend-shadow.cjs');
    try {
      copyFileSync(join(root, 'test', 'backend-shadow.cjs'), entry);
      const child = spawnSync(process.execPath, [entry], {cwd:dir, encoding:'utf8',
        env:{...process.env, PLANETARY_NODE_MODULE:root}});
      assert.equal(child.status, 0, child.stderr);
      const report = JSON.parse(child.stdout);
      assert.equal(report.count, 10);
      assert.ok(Number.isFinite(report.maxArcseconds));
      assert.ok(report.maxArcseconds <= 1, `sample maximum ${report.maxArcseconds} arcseconds`);
    } finally { unlinkSync(entry); rmdirSync(dir); }
  });
