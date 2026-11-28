# Planetary v1 for Node.js and TypeScript

This source interface exposes the existing [`virgostars-planetary` Rust v1
contract](PLANETARY_V1_CONTRACT.md) through a separate Node-API addon in
`bindings/planetary-node`. Its versioned public surface is `PlanetaryEngine`,
`PLANETS`, `PlanetaryError` and the types in `index.d.ts`. It does not promote
the older `bindings/node` facade, SPK, stars or Desktop to stable. The adapter
contains no separate ephemeris arithmetic. Its package is private and is not
published on npm; the source checkout and compiled addon are needed.
The official v1 source release is identified by the GitHub release and Git tag
`planetary-node-v1.0.0`; a change merged to `main` is not by itself evidence
that the release has been published. See the [release notes](PLANETARY_NODE_V1_RELEASE_NOTES.md).

From a complete source checkout, with Node.js 20 or later and a Rust toolchain.
Once the release tag has been published, the source can be obtained with:

```sh
git clone --branch planetary-node-v1.0.0 https://github.com/Cesare-ml/VirgoStars-Ephemeris.git
cd VirgoStars-Ephemeris
```

Build and check it with:

```sh
cd bindings/planetary-node
npm ci --ignore-scripts
npm run build
npm test
npm run test:types
```

Cargo builds against the adjacent Rust workspace crates and the committed lock
file. Dependencies may need to be fetched on a first build; the addon does not
fetch astronomical data. Node's addon is platform-specific and must be built
for the target platform. `typescript` 5.8.3 (Apache-2.0) is a development-only
test dependency; its license is supplied with its package. Node-API, `napi`
and `napi-derive` are also used by the existing experimental binding. The
project source remains subject to CPAL-1.0 and its attribution requirements.

In a consumer, point `require` to the built `bindings/planetary-node` directory
in that checkout, or otherwise make that directory resolvable as a module:

```js
const { PlanetaryEngine, PLANETS } = require('/path/to/checkout/bindings/planetary-node');
const engine = new PlanetaryEngine('/path/to/classic-de441.eph');
const result = engine.calculateUt1(PLANETS, {
  jdUt1: 2451545.0, deltaTSeconds: 64, uncertaintySeconds: 2,
  source: 'example estimate'
});
console.log(result.positions[0].eclipticLongitudeDeg);
engine.close();
```

All parameters above are required. The file must be supplied and verified by
the caller; there is no bundled kernel, network download or fallback. The
engine retains its own open reader and calculations are synchronous. `close()`
releases the file and is idempotent; later calculations fail with
`ENGINE_CLOSED`. A request
accepts a nonempty, duplicate-free selection of `PLANETS` and returns all
results in the requested order or throws without a partial result. Mars through
Pluto are identified explicitly as **system barycenters**.

The input is Julian Date **UT1**, with caller-supplied ΔT = TT−UT1, its source
and nonnegative uncertainty in seconds. The accepted UT1 interval is the
proleptic Gregorian astronomical-year range −12999 through 3999, subject to
file coverage and neighboring samples. Returned apparent directions are
geocentric, mixed ecliptic/equinox of date and corresponding equator of date;
angles are degrees and distance is AU. The `compatibility*` rates are in
degrees/TDB day or AU/TDB day and **are not derivatives of the returned
positions**. The uncertainty is a caller assertion, not an angular error bound.
See the Rust contract for corrections, reference comparisons and limitations.

`PlanetaryError.code` is one of `INVALID_ARGUMENT`, `INVALID_TARGETS`,
`INVALID_TIME`, `INVALID_SOURCE`, `OUT_OF_RANGE`, `ORIENTATION`, `CALCULATION`,
`EPHEMERIS_FILE`, `ENGINE_CLOSED`, `NATIVE_MISSING`, `NATIVE_LOAD` or `UNKNOWN`. A calculation
failure identifies its target when available; other errors have `target = null`.
Messages and chained causes are diagnostic and are not stable machine-readable
contracts. Consumers should handle unknown codes for forward compatibility.
Compatible changes preserve these meanings and the public field units; a
breaking change needs a new major version or explicitly separate interface.

Future npm distributions are named `vs-ephemeris` and, once published, are
installed with `npm install vs-ephemeris`. The earlier 1.1.0 release remains
available separately as `virgostars-planetary-node`; this rename does not alter
the contents or ownership of that published release. The package contains
prebuilt platform-specific addons, original source, license and third-party
notices; it performs no runtime or install-time ephemeris download. The initial
release assembly requires Windows x64, Linux x64, macOS x64 and macOS arm64
builds. Unsupported platforms fail explicitly instead of downloading a binary.
GitHub source releases and npm publication are separate events; this document
alone does not assert that `vs-ephemeris` has been published on npm.

The automated test suite uses a fictional generated kernel and compares each
mapped result field with a separate Rust v1 consumer. With `DE441_PATH` set,
it also tests the real file at ancient, modern and future samples, checks exact
UT1 endpoints and runs a separate consumer process. That parity is adapter
validation, not an independent scientific accuracy assessment. TypeScript
declarations are checked with both valid and intentionally invalid examples.
CI builds and tests the adapter on Windows, Linux and macOS without external
kernels.

An additional opt-in shadow test loads the existing local backend astrology
module in a separate process and compares ten geocentric longitudes at J2000;
it does not replace the backend provider, start the server or access a database.
Set `DE441_PATH` to a full classic kernel and `BACKEND_ASTROLOGY_FUNC` to the
local `services/astrology/func.js` with its existing dependencies installed.
The backend uses its existing Swiss provider and configuration; the adapter
uses caller-supplied DE441. In this fictional test only, the backend's UTC
calendar numbers are treated as UT1 and ΔT=64 seconds is supplied explicitly.
The test requires the largest longitude difference to be no more than 1″. On
Windows on 2026-11-28 the sample maximum was 0.088133″. The exact Swiss data
source was not independently identified; this one case is neither evidence of
full backend compatibility nor independent validation or historical ΔT accuracy.
