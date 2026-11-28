// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): build the separately scoped Node adapter.
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const names = { win32: 'virgostars_planetary_node_native.dll', darwin: 'libvirgostars_planetary_node_native.dylib', linux: 'libvirgostars_planetary_node_native.so' };
const name = names[process.platform];
if (!name) throw new Error(`Unsupported platform: ${process.platform}`);
const result = spawnSync('cargo', ['build', '--release', '--locked'], { cwd: root, stdio: 'inherit', shell: process.platform === 'win32' });
if (result.status !== 0) process.exit(result.status ?? 1);
mkdirSync(join(root, 'native'), { recursive: true });
const target = resolve(root, process.env.CARGO_TARGET_DIR || 'target');
copyFileSync(join(target, 'release', name), join(root, 'native', 'virgostars_planetary.node'));
