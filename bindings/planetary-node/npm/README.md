# VirgoStars Planetary for Node.js

Versioned Node.js and TypeScript planetary API backed by the VirgoStars Rust
core. Requires Node.js 20 or later and a separately supplied classic DE441 file.
The package includes prebuilt native addons for Windows x64, Linux x64 (glibc),
macOS Intel and macOS Apple Silicon; no installer downloads are performed.
Linux binaries are built on Ubuntu 22.04; other distributions and architectures
need separate validation. There is no ephemeris-file download or fallback.

```js
const { PlanetaryEngine, PLANETS } = require('vs-ephemeris');
const engine = new PlanetaryEngine('/path/to/de441.eph');
try {
  const result = engine.calculateUt1(PLANETS, {
    jdUt1: 2451545.0, deltaTSeconds: 64, uncertaintySeconds: 2,
    source: 'example estimate'
  });
  console.log(result.positions[0].eclipticLongitudeDeg);
} finally { engine.close(); }
```

UT1 and ΔT are caller-supplied. Outputs are apparent geocentric mixed ecliptic
and corresponding equatorial coordinates in degrees and AU; Mars through Pluto
are system barycenters. Compatibility rates per TDB day are not derivatives
of the returned positions. The Rust and Node contract and its scientific
limitations are described in the [Node v1 documentation](https://github.com/Cesare-ml/VirgoStars-Ephemeris/blob/main/docs/PLANETARY_NODE_V1.md).

The additive modern-epoch interface for lunar points, Chiron and explicitly
supplied stellar astrometry is described in the [extended contract](https://github.com/Cesare-ml/VirgoStars-Ephemeris/blob/main/docs/PLANETARY_EXTENDED_V1.md).
It uses true frames of date that differ from the planetary v1 mixed ecliptic.
Chiron requires an additional, separately supplied type-21 SPK. The package
includes a separately attributed subset of 411 IAU names linked to HIP
identifiers; 289 have HIP2 astrometry (280 strict and nine previously reviewed
traditional solutions), and the rest are
name-only. No SPK or DE441 file is bundled.

```js
const { StarCatalog } = require('vs-ephemeris');
const stars = StarCatalog.builtin();
console.log(stars.lookup('Regulus'));
```

The catalog has no radial velocities. Position calculations require an explicit
choice to reject missing velocity or assume zero; the latter can introduce
epoch-dependent error. Review `data/README.md` in the package for sources,
terms, validation and scientific limitations.

Source: [VirgoStars-Ephemeris](https://github.com/Cesare-ml/VirgoStars-Ephemeris).
Original source is licensed under CPAL-1.0, including the applicable
“Powered by VirgoStars” attribution. See LICENSE, NOTICE and the bundled
third-party dependency notices. External DE441 data have separate terms.
