// SPDX-License-Identifier: CPAL-1.0. Powered by VirgoStars; see LICENSE.
// Modification (2026-11-28): assemble an explicit, offline-installable npm package.
import { copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const binding = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(binding, '../..');
const [inputArg, outputArg, mode] = process.argv.slice(2);
if (!inputArg || !outputArg || (mode && mode !== '--test-only')) {
  throw new Error('Usage: node scripts/assemble-npm.mjs <native-binaries> <new-output-dir> [--test-only]');
}
const input = resolve(inputArg), output = resolve(outputArg);
if (!output.startsWith(repo + sep) || existsSync(output)) {
  throw new Error('Output must be a new path inside the checkout.');
}
const supported = ['win32-x64', 'linux-x64', 'darwin-x64', 'darwin-arm64'];
const present = supported.filter(platform => {
  const file = join(input, platform, 'virgostars_planetary.node');
  return existsSync(file) && lstatSync(file).isFile() && !lstatSync(file).isSymbolicLink();
});
if ((!mode && present.length !== supported.length) || (mode && present.length === 0)) {
  throw new Error(`Missing native builds: ${supported.filter(x => !present.includes(x)).join(', ')}`);
}
function matchesPlatform(platform, bytes) {
  if (bytes.length < 64) return false;
  if (platform === 'win32-x64') {
    if (bytes[0] !== 0x4d || bytes[1] !== 0x5a) return false;
    const pe = bytes.readUInt32LE(0x3c);
    return pe <= bytes.length - 6 && bytes.readUInt32LE(pe) === 0x00004550 && bytes.readUInt16LE(pe + 4) === 0x8664;
  }
  if (platform === 'linux-x64') {
    return bytes.subarray(0, 4).equals(Buffer.from([0x7f, 0x45, 0x4c, 0x46])) &&
      bytes[4] === 2 && bytes[5] === 1 && bytes.readUInt16LE(18) === 0x3e;
  }
  const cpu = platform === 'darwin-x64' ? 0x01000007 : 0x0100000c;
  return bytes.readUInt32LE(0) === 0xfeedfacf && bytes.readUInt32LE(4) === cpu;
}
for (const platform of present) {
  const binary = readFileSync(join(input, platform, 'virgostars_planetary.node'));
  if (!matchesPlatform(platform, binary)) throw new Error(`Wrong binary format or architecture: ${platform}`);
}
const notices = join(repo, 'bindings/planetary-python/python/virgostars_planetary/_licenses/THIRD_PARTY_RUST.txt');
if (!existsSync(notices)) throw new Error('Third-party license notices are missing.');
if (!mode) {
  const state = spawnSync('git', ['status', '--porcelain', '--untracked-files=all', '--',
    'Cargo.toml', 'Cargo.lock', 'crates/planetary', 'crates/ephemeris-core', 'bindings/planetary-node',
    'bindings/planetary-python/python/virgostars_planetary/_licenses', 'bindings/planetary-python/python/virgostars_planetary/data', 'LICENSE', 'NOTICE',
    'THIRD_PARTY_NOTICES.md', 'third_party/ERFA_LICENSE.txt'],
  {cwd:repo, encoding:'utf8'});
  if (state.status !== 0 || state.stdout.trim()) throw new Error('Package sources must be committed and clean.');
}
const git = spawnSync('git', ['ls-files', '-z', '--', 'Cargo.toml', 'Cargo.lock', 'crates/planetary',
  'crates/ephemeris-core', 'bindings/planetary-node/Cargo.toml', 'bindings/planetary-node/Cargo.lock',
  'bindings/planetary-node/build.rs', 'bindings/planetary-node/src', 'bindings/planetary-node/index.js',
  'bindings/planetary-node/index.d.ts', 'bindings/planetary-node/package.json',
  'bindings/planetary-node/scripts/build-native.mjs', 'bindings/planetary-python/python/virgostars_planetary/data'], {cwd: repo, encoding: 'utf8'});
if (git.status !== 0) throw new Error(`Could not list tracked source: ${git.stderr}`);
const sources = git.stdout.split('\0').filter(Boolean);
if (!sources.includes('crates/planetary/src/lib.rs') || !sources.includes('crates/ephemeris-core/src/lib.rs')) {
  throw new Error('Required Rust sources are missing.');
}
mkdirSync(output, {recursive: false});
function copy(source, dest) {
  const stat = lstatSync(source);
  if (!stat.isFile() || stat.isSymbolicLink()) throw new Error('Expected a regular source file.');
  mkdirSync(dirname(dest), {recursive: true});
  copyFileSync(source, dest);
}
for (const file of sources) {
  if (file.startsWith('/') || file.split('/').includes('..')) throw new Error('Unsafe tracked path.');
  copy(join(repo, file), join(output, 'source', file));
}
for (const file of ['index.js', 'index.d.ts']) copy(join(binding, file), join(output, file));
copy(join(binding, 'npm', 'README.md'), join(output, 'README.md'));
for (const file of ['LICENSE', 'NOTICE', 'THIRD_PARTY_NOTICES.md', 'third_party/ERFA_LICENSE.txt']) copy(join(repo, file), join(output, file));
copy(notices, join(output, 'THIRD_PARTY_LICENSES.txt'));
for (const file of ['iau_hip2.json', 'README.md']) {
  copy(join(repo, 'bindings/planetary-python/python/virgostars_planetary/data', file), join(output, 'data', file));
}
const digests = {};
for (const platform of present) {
  const file = join(input, platform, 'virgostars_planetary.node');
  copy(file, join(output, 'native', platform, 'virgostars_planetary.node'));
  digests[platform] = createHash('sha256').update(readFileSync(file)).digest('hex');
}
writeFileSync(join(output, 'native', 'sha256.json'), JSON.stringify(digests, null, 2) + '\n');
const manifest = {
  name: 'vs-ephemeris', version: '1.1.0', private: !!mode,
  description: 'Node.js and TypeScript planetary API backed by the VirgoStars Rust core',
  license: 'CPAL-1.0', main: 'index.js', types: 'index.d.ts', engines: {node: '>=20'},
  repository: {type: 'git', url: 'https://github.com/Cesare-ml/VirgoStars-Ephemeris.git'},
  files: ['index.js', 'index.d.ts', 'README.md', 'data', 'native', 'source', 'LICENSE', 'NOTICE', 'THIRD_PARTY_NOTICES.md', 'third_party', 'THIRD_PARTY_LICENSES.txt']
};
writeFileSync(join(output, 'package.json'), JSON.stringify(manifest, null, 2) + '\n');
console.log(JSON.stringify({output, platforms: present, testOnly: !!mode, sourceFiles: sources.length}));
