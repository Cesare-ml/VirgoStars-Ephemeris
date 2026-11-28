// VirgoStars-Ephemeris Node binding loader regression test.
// Licensed CPAL-1.0 (see LICENSE); "Powered by VirgoStars" attribution applies.
// Modification (2026-11-28): test missing and invalid native binaries.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { copyFileSync, mkdirSync, mkdtempSync, rmdirSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

test('native loader distinguishes an absent binary from a broken binary and retries', () => {
  const source = join(dirname(fileURLToPath(import.meta.url)), '..');
  const dir = mkdtempSync(join(tmpdir(), 'vse-native-loader-'));
  const files = ['index.js', 'star-catalog.js', 'house-diagnostics.js'];
  const nativeDir = join(dir, 'native');
  const addon = join(nativeDir, 'virgostars_ephemeris.node');
  try {
    for (const file of files) copyFileSync(join(source, file), join(dir, file));
    const binding = createRequire(join(dir, 'index.js'))(join(dir, 'index.js'));
    assert.throws(() => binding.loadNative(), error => error.code === 'E_NATIVE_MISSING');
    assert.throws(() => binding.julday(2000, 1, 1, 12, true), error => error.code === 'E_NATIVE_MISSING');

    mkdirSync(nativeDir);
    writeFileSync(addon, 'not a native addon');
    assert.throws(() => binding.loadNative(), error => error.code === 'E_NATIVE_LOAD' && !!error.cause);
    assert.throws(() => new binding.Engine('any.eph'), error => error.code === 'E_NATIVE_LOAD');
    assert.throws(() => binding.julday(2000, 1, 1, 12, true), error => error.code === 'E_NATIVE_LOAD');
    unlinkSync(addon);
    rmdirSync(nativeDir);
    assert.throws(() => binding.loadNative(), error => error.code === 'E_NATIVE_MISSING');
  } finally {
    // Remove only the files created by this test, without recursive deletion.
    for (const file of files) {
      try { unlinkSync(join(dir, file)); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    }
    try { unlinkSync(addon); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    try { rmdirSync(nativeDir); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    rmdirSync(dir);
  }
});
