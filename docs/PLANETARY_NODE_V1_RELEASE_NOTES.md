# VirgoStars Planetary Node v1.0.0

The `planetary-node-v1.0.0` release defines a stable, separately scoped Node.js
and TypeScript interface over [`virgostars-planetary` Rust v1](PLANETARY_V1_CONTRACT.md).
The contract and build instructions are in [Planetary v1 for Node.js and
TypeScript](PLANETARY_NODE_V1.md). The source is distributed through the Git
tag, with a platform-specific addon built locally; the package is private and
is not published to npm. The older Node facade, other Rust core interfaces,
SPK, stars, Desktop and the production backend are not promoted by this release.

The caller supplies a classic DE441 file, Julian Date UT1, ΔT = TT−UT1, its
source and uncertainty. There is no bundled kernel, automatic download or
fallback. The supported UT1 interval covers astronomical Gregorian years
−12999 through 3999, subject to data coverage and neighboring samples. Results
are apparent geocentric mixed ecliptic/equinox of date and corresponding
equatorial directions, in degrees and AU. Mars through Pluto are system
barycenters. Compatibility rates are degrees/TDB day or AU/TDB day and are
not derivatives of the returned positions. The source and uncertainty of ΔT are
caller assertions, not a guarantee of historical physical accuracy.

## Verification

- The implementation merged in [PR #664](https://github.com/Cesare-ml/VirgoStars-Ephemeris/pull/664)
  passed read-only CI builds, synthetic-data tests and TypeScript checks on
  Windows, Linux and macOS. CI used no external ephemeris kernel.
- On Windows, a clean source archive of implementation merge commit
  `c6ba9afa36b65526609c14dbb21f4c4d527e41da` was built using
  `npm ci --offline --ignore-scripts`, `npm run build`, `npm run test:types`
  and `npm test`. With the caller-supplied full DE441 and local backend module,
  all seven Node tests passed, including exact UT1 range boundaries and a
  separately launched consumer.
- Node results matched all mapped Rust v1 fields on fictional data and at three
  full-DE441 epochs. This tests adapter parity, not independent ephemeris
  accuracy. The isolated J2000 backend shadow test used a synthetic ΔT
  assumption and found a maximum 0.088133″ longitude difference among the ten
  targets, below its 1″ sample threshold. The backend's exact Swiss data source
  was not independently identified. This one sample does not validate full
  backend compatibility or authorize production replacement.
- The separate [Rust planetary release notes](PLANETARY_V1_RELEASE_NOTES.md)
  document the sampled Swiss comparisons, independent Horizons fixtures,
  thresholds and scientific limitations. Those results do not establish a
  continuous accuracy bound or the uncertainty of ancient Earth rotation.

The project source is licensed under [CPAL-1.0](../LICENSE), including the
applicable VirgoStars attribution. TypeScript is a development-only dependency
with its own Apache-2.0 license; other dependencies and external data retain
their own terms. No DE441 file is included or redistributed by this release.
