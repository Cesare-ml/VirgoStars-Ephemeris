// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): reject incomplete or unsafe npm releases.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, mkdirSync, writeFileSync, unlinkSync, rmdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
test('release assembly refuses incomplete native builds before creating output', () => {
  const output = join(root, 'dist', `must-not-exist-${randomUUID()}`);
  const result = spawnSync(process.execPath,
    [join(root, 'scripts', 'assemble-npm.mjs'), join(root, 'native'), output], {cwd:root, encoding:'utf8'});
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /Missing native builds/);
  assert.equal(existsSync(output), false);
});
test('assembly refuses a wrongly labelled native binary', () => {
  const temp = mkdtempSync(join(tmpdir(), 'vse-npm-arch-'));
  const target = join(temp, 'linux-x64');
  const binary = join(target, 'virgostars_planetary.node');
  const output = join(root, 'dist', `must-not-exist-${randomUUID()}`);
  try {
    mkdirSync(target);
    writeFileSync(binary, Buffer.alloc(100));
    const result = spawnSync(process.execPath,
      [join(root, 'scripts', 'assemble-npm.mjs'), temp, output, '--test-only'], {cwd:root, encoding:'utf8'});
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /Wrong binary format or architecture/);
    assert.equal(existsSync(output), false);
  } finally { unlinkSync(binary); rmdirSync(target); rmdirSync(temp); }
});
